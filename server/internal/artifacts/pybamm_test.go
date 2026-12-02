package artifacts

import (
	"crypto/sha256"
	"encoding/json"
	"fmt"
	"strings"
	"testing"
)

func TestRetainedPyBaMMFile(t *testing.T) {
	const session = "ddfc14b4-7779-4da7-a450-f81ab93301d1"
	digest := strings.Repeat("a", 64)
	prompt := `PERO_PYBAMM_V1 {"experiment":"c20-t308","method_sha256":"` + digest + `"}`
	start := `PERO_PYBAMM_START {"experiment":"c20-t308","session":"` + session + `"}`
	series := "[" + strings.Repeat("1,", 60) + "1]"
	content := `{"method_id":"pybamm-dfn-chen2020-v1","experiment":{"id":"c20-t308"},"method_sha256":"` + digest + `","time_s":` + series + `,"voltage_v":` + series + `,"current_a":` + series + `,"discharge_capacity_ah":` + series + `}` + "\n"
	path := "pybamm-results/" + session + "/result.jsonl"
	delivered := func(content, name, from string) string {
		receipt, err := json.Marshal(map[string]string{"sha256": fmt.Sprintf("%x", sha256.Sum256([]byte(content))), "session": from, "path": name, "content": content})
		if err != nil {
			t.Fatal(err)
		}
		return "PERO_PYBAMM_RESULT " + string(receipt)
	}
	result := delivered(content, path, session)
	for _, test := range []struct {
		name, prompt, session string
		messages              []string
		valid                 bool
	}{
		{"delivered", prompt, session, []string{start, result}, true},
		{"identical redelivery", prompt, session, []string{start, result, result}, true},
		{"ordinary conversation", "read the paper", session, []string{start, result}, false},
		{"missing start", prompt, session, []string{result}, false},
		{"changed session", prompt, "f8c67144-fcd5-4804-b673-c2b5a0be383b", []string{start, result}, false},
		{"changed experiment", strings.Replace(prompt, "c20-t308", "c10-t308", 1), session, []string{start, result}, false},
		{"different method", strings.Replace(prompt, digest, strings.Repeat("b", 64), 1), session, []string{start, result}, false},
		{"wrong content digest", prompt, session, []string{start, strings.Replace(result, `"sha256":"`, `"sha256":"0`, 1)}, false},
		{"file outside result session", prompt, session, []string{start, delivered(content, "another/result.jsonl", session)}, false},
		{"different result session", prompt, session, []string{start, delivered(content, path, "somewhere-else")}, false},
		{"conflicting results", prompt, session, []string{start, result, delivered(content+" ", path, session)}, false},
		{"partial result", prompt, session, []string{start, delivered(strings.Replace(content, series, "[]", 1), path, session)}, false},
	} {
		t.Run(test.name, func(t *testing.T) {
			got := PyBaMMResult(test.prompt, test.session, test.messages)
			if (got != nil) != test.valid {
				t.Fatalf("file present = %v", got != nil)
			}
			if got != nil && (got.Content != content || got.Path != path || got.SHA256 != fmt.Sprintf("sha256:%x", sha256.Sum256([]byte(content)))) {
				t.Fatal("original result changed")
			}
		})
	}
}
