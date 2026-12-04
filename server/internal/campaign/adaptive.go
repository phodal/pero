package campaign

import (
	"encoding/json"
	"strings"

	"github.com/phodal/pero/server/internal/runref"
)

const (
	AdaptivePyBaMM     = "pybamm_adaptive_v1"
	AdaptiveTrialCount = 2
	AdaptiveInputCount = 3

	voltagePolicyVersion = "pybamm_terminal_voltage_v1"
	voltageThreshold     = 3.9
	lowerRateExperiment  = "c05-t308"
	higherRateExperiment = "c20-t308"
)

func (p PlanRef) RequiresReview() bool {
	return p.Mode == ReviewedPyBaMM || p.Mode == AdaptivePyBaMM
}

func (p PlanRef) FrozenInputCount() int {
	if p.Mode == AdaptivePyBaMM {
		return p.TrialCount + AdaptiveInputCount - AdaptiveTrialCount
	}
	return p.TrialCount
}

// AdaptiveInputsValid admits an initial trial and two ordered, preapproved
// alternatives from the same locked method. The policy releases at most one.
func AdaptiveInputsValid(prompts []string) bool {
	if len(prompts) != AdaptiveInputCount {
		return false
	}
	var method string
	for i, prompt := range prompts {
		body, ok := strings.CutPrefix(prompt, "PERO_PYBAMM_V1 ")
		var input struct {
			Experiment string `json:"experiment"`
			Method     string `json:"method_sha256"`
		}
		if !ok || json.Unmarshal([]byte(body), &input) != nil || !digestOK(input.Method) {
			return false
		}
		canonical, err := json.Marshal(input)
		if err != nil || string(canonical) != body {
			return false
		}
		switch i {
		case 0:
			if input.Experiment != "c05-t298" && input.Experiment != "c10-t298" {
				return false
			}
			method = input.Method
		case 1:
			if input.Experiment != lowerRateExperiment || input.Method != method {
				return false
			}
		case 2:
			if input.Experiment != higherRateExperiment || input.Method != method {
				return false
			}
		}
	}
	return true
}

type AdaptiveChoice struct {
	Policy          string     `json:"policy"`
	Run             runref.Ref `json:"run"`
	EvidenceDigest  string     `json:"evidence_digest"`
	TerminalVoltage float64    `json:"terminal_voltage_v"`
	Threshold       float64    `json:"threshold_v"`
	Experiment      string     `json:"experiment"`
	InputIndex      int        `json:"input_index"`
	Reason          string     `json:"reason"`
}

func (e Evidence) ChooseAdaptiveTrial() *AdaptiveChoice {
	if e.Status != "consistent" || e.TerminalVoltage == nil || e.Digest == "" {
		return nil
	}
	choice := AdaptiveChoice{
		Policy: voltagePolicyVersion, Run: e.Run, EvidenceDigest: e.Digest,
		TerminalVoltage: *e.TerminalVoltage, Threshold: voltageThreshold,
		Experiment: lowerRateExperiment, InputIndex: 1, Reason: "below_voltage_threshold",
	}
	if choice.TerminalVoltage >= voltageThreshold {
		choice.Experiment, choice.InputIndex, choice.Reason = higherRateExperiment, 2, "at_or_above_voltage_threshold"
	}
	return &choice
}
