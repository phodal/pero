// Package runconversation binds owner replies to review points on one live ACP session.
package runconversation

import (
	"errors"
	"strings"
)

var (
	ErrInvalid  = errors.New("invalid conversation input")
	ErrConflict = errors.New("this conversation has moved to another review")
)

type Action struct {
	RequestID string `json:"request_id"`
	Kind      string `json:"kind"`
	Text      string `json:"text"`
}

type Message struct {
	Action
	Turn     int    `json:"turn"`
	Delivery string `json:"delivery"`
}

type Review struct {
	SessionID  string `json:"session_id"`
	Turn       int    `json:"turn"`
	PreviousID string `json:"previous_id,omitempty"`
}

type State struct {
	Owner     string    `json:"owner"`
	SessionID string    `json:"session_id"`
	Turn      int       `json:"turn"`
	Messages  []Message `json:"messages"`
}

type View struct {
	SessionID string    `json:"session_id"`
	Turn      int       `json:"turn"`
	CanReply  bool      `json:"can_reply"`
	Messages  []Message `json:"messages"`
}

func (s State) View(live, completed bool) View {
	messages := append([]Message{}, s.Messages...)
	if completed && len(messages) > 0 {
		last := &messages[len(messages)-1]
		if last.Kind == "finish" && last.Delivery == "unknown" {
			last.Delivery = "delivered"
		}
	}
	return View{s.SessionID, s.Turn, live && s.Turn > len(s.Messages), messages}
}

func (s *State) Submit(session string, turn int, action Action) (Message, error) {
	if strings.TrimSpace(action.RequestID) == "" || len(action.RequestID) > 128 || strings.ContainsAny(action.RequestID, "/\\") ||
		(action.Kind != "reply" && action.Kind != "finish") ||
		(action.Kind == "finish" && action.Text != "") || (action.Kind == "reply" && (strings.TrimSpace(action.Text) == "" || len(action.Text) > 8192 || strings.ContainsRune(action.Text, 0))) {
		return Message{}, ErrInvalid
	}
	for _, message := range s.Messages {
		if message.RequestID == action.RequestID {
			if message.Action != action || message.Turn != turn || session != s.SessionID {
				return Message{}, ErrConflict
			}
			return message, nil
		}
	}
	if s.SessionID == "" || s.SessionID != session || turn != s.Turn || len(s.Messages) >= turn {
		return Message{}, ErrConflict
	}
	m := Message{Action: action, Turn: turn, Delivery: "accepted"}
	s.Messages = append(s.Messages, m)
	return m, nil
}

// Poll releases an accepted input once. Loss of its HTTP response leaves an
// unknown delivery. Only the next completed ACP turn confirms the prior reply.
func (s *State) Poll(r Review) (*Action, error) {
	if strings.TrimSpace(r.SessionID) == "" || len(r.SessionID) > 256 || r.Turn < 1 {
		return nil, ErrInvalid
	}
	if s.SessionID != "" && s.SessionID != r.SessionID {
		return nil, ErrConflict
	}
	if r.Turn != s.Turn && r.Turn != s.Turn+1 {
		return nil, ErrConflict
	}
	if r.Turn == 1 {
		if r.PreviousID != "" {
			return nil, ErrConflict
		}
	} else {
		if len(s.Messages) < r.Turn-1 {
			return nil, ErrConflict
		}
		previous := &s.Messages[r.Turn-2]
		if previous.Kind != "reply" || previous.RequestID != r.PreviousID || previous.Delivery == "accepted" {
			return nil, ErrConflict
		}
		previous.Delivery = "delivered"
	}
	s.SessionID, s.Turn = r.SessionID, r.Turn
	if len(s.Messages) < r.Turn {
		return nil, nil
	}
	next := &s.Messages[r.Turn-1]
	if next.Delivery != "accepted" {
		return nil, nil
	}
	next.Delivery = "unknown"
	action := next.Action
	return &action, nil
}

type Summary struct {
	RunID  string `json:"run_id"`
	TaskID string `json:"task_id"`
	Title  string `json:"title"`
	Status string `json:"status"`
}
