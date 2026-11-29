package researchdispatch

import "testing"

func TestAdmitNamesTheMachineOutcome(t *testing.T) {
	enrolled := Machine{ID: "worker", Enrolled: true, Enabled: true}
	onlineOnly := enrolled
	onlineOnly.Enrolled = false
	onlineOnly.Online = true
	disabled := enrolled
	disabled.Enabled = false
	disabled.Online = true
	busy := enrolled
	busy.Occupied = true
	busy.Online = true
	cases := []struct {
		name    string
		machine *Machine
		want    error
	}{
		{name: "enrolled idle", machine: &enrolled},
		{name: "offline enrolled", machine: &enrolled},
		{name: "missing", want: ErrNoMachine},
		{name: "online without enrollment", machine: &onlineOnly, want: ErrNoMachine},
		{name: "disabled", machine: &disabled, want: ErrUnavailable},
		{name: "busy", machine: &busy, want: ErrBusy},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			if err := Admit(tc.machine); err != tc.want {
				t.Fatalf("Admit() = %v, want %v", err, tc.want)
			}
		})
	}
}

func TestReceiptKeysKeepCreateAndDispatchApart(t *testing.T) {
	create, dispatch, err := ReceiptKeys("client_abc", "request-1")
	if err != nil || create == dispatch || create != "client:client_abc:research-create:request-1" || dispatch != "client:client_abc:research-dispatch:request-1" {
		t.Fatalf("keys %q %q %v", create, dispatch, err)
	}
	again, _, err := ReceiptKeys("client_abc", "request-1")
	if err != nil || again != create {
		t.Fatal(err)
	}
	if _, _, err = ReceiptKeys("client_abc", " request-1"); err != ErrRequest {
		t.Fatal(err)
	}
	if _, _, err = ReceiptKeys("client_abc", ""); err != ErrRequest {
		t.Fatal(err)
	}
}
