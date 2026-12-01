package artifacts

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"regexp"
	"slices"
	"strings"
)

const PyBaMMResultID = "pybamm-result"

var pybammSessionID = regexp.MustCompile(`^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$`)

// PyBaMMFile is the original JSONL delivered by the frozen method in its Run
// journal. A content receipt says nothing about scientific acceptance.
type PyBaMMFile struct {
	Path, SHA256, Content string
}

// PyBaMMResult projects the result envelope emitted by the #59 ACP method.
// The caller supplies messages from one completed Run and its opened ACP session.
func PyBaMMResult(prompt, session string, messages []string) *PyBaMMFile {
	input, ok := strings.CutPrefix(prompt, "PERO_PYBAMM_V1 ")
	var binding struct {
		Experiment string `json:"experiment"`
		Method     string `json:"method_sha256"`
	}
	if !ok || !pybammSessionID.MatchString(session) || json.Unmarshal([]byte(input), &binding) != nil ||
		binding.Experiment == "" || !digestPattern.MatchString("sha256:"+binding.Method) {
		return nil
	}
	var payload string
	var started bool
	for _, message := range messages {
		if raw, ok := strings.CutPrefix(message, "PERO_PYBAMM_START "); ok {
			var start struct{ Experiment, Session string }
			if json.Unmarshal([]byte(raw), &start) != nil || start.Session != session || start.Experiment != binding.Experiment {
				return nil
			}
			started = true
		}
		if raw, ok := strings.CutPrefix(message, "PERO_PYBAMM_RESULT "); ok {
			if !started || raw == "" || (payload != "" && raw != payload) {
				return nil
			}
			payload = raw
		}
	}
	var receipt struct{ Content, Path, SHA256, Session string }
	if payload == "" || json.Unmarshal([]byte(payload), &receipt) != nil || receipt.Session != session ||
		receipt.Path != "pybamm-results/"+session+"/result.jsonl" {
		return nil
	}
	hash := sha256.Sum256([]byte(receipt.Content))
	if hex.EncodeToString(hash[:]) != receipt.SHA256 {
		return nil
	}
	var record struct {
		Experiment struct {
			ID string `json:"id"`
		} `json:"experiment"`
		Method   string     `json:"method_sha256"`
		MethodID string     `json:"method_id"`
		Time     []*float64 `json:"time_s"`
		Voltage  []*float64 `json:"voltage_v"`
		Current  []*float64 `json:"current_a"`
		Capacity []*float64 `json:"discharge_capacity_ah"`
	}
	if json.Unmarshal([]byte(receipt.Content), &record) != nil || record.Experiment.ID != binding.Experiment || record.Method != binding.Method ||
		record.MethodID != "pybamm-dfn-chen2020-v1" {
		return nil
	}
	// The frozen v1 transport contains four 61-sample series. Compute checks
	// their scientific values against its reference separately.
	for _, series := range [][]*float64{record.Time, record.Voltage, record.Current, record.Capacity} {
		if len(series) != 61 || slices.Contains(series, nil) {
			return nil
		}
	}
	return &PyBaMMFile{Path: receipt.Path, SHA256: "sha256:" + receipt.SHA256, Content: receipt.Content}
}
