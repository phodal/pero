package runconversation

import "testing"

func TestOwnerConversation(t *testing.T) {
	s := State{Owner: "owner"}
	review := Review{SessionID: "session", Turn: 1}
	if got, e := s.Poll(review); got != nil || e != nil {
		t.Fatal(got, e)
	}
	action := Action{"follow-up", "reply", "Review sample B"}
	if m, e := s.Submit("session", 1, action); m.Delivery != "accepted" || e != nil {
		t.Fatal(m, e)
	}
	if _, e := s.Submit("other", 1, action); e != ErrConflict {
		t.Fatal(e)
	}
	if got, e := s.Poll(review); got == nil || *got != action || e != nil {
		t.Fatal(got, e)
	}
	if got, e := s.Poll(review); got != nil || e != nil {
		t.Fatal("replayed after response loss", got, e)
	}
	if m, e := s.Submit("session", 1, action); m.Delivery != "unknown" || e != nil {
		t.Fatal(m, e)
	}
	if _, e := s.Poll(Review{"session", 2, "wrong"}); e != ErrConflict {
		t.Fatal(e)
	}
	if _, e := s.Poll(Review{"session", 2, "follow-up"}); e != nil {
		t.Fatal(e)
	}
	view := s.View(true, false)
	if !view.CanReply || view.Messages[0].Delivery != "delivered" {
		t.Fatal(view)
	}
	end := Action{"finished", "finish", ""}
	if _, e := s.Submit("session", 2, end); e != nil {
		t.Fatal(e)
	}
	if got, e := s.Poll(Review{"session", 2, "follow-up"}); got == nil || *got != end || e != nil {
		t.Fatal(got, e)
	}
	if m := s.View(false, true).Messages[1]; m.Delivery != "delivered" {
		t.Fatal(m)
	}
}
