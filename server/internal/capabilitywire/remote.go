package capabilitywire

import "strings"

// DefaultRemoteAllow matches protocol/fixtures/protocol-ready/corpus.json remoteAllow.
// A successful Admit against this set is still not a grant.
var DefaultRemoteAllow = []string{
	"paper.read",
	"run.observe",
	"run.dispatch",
	"device.files.pick",
	"device.files.transfer",
}

// RemoteAllowPair maps a corpus remoteAllow id onto capability/operation.
func RemoteAllowPair(id string) (capability, operation string, ok bool) {
	switch id {
	case "device.files.pick":
		return "device", "pick", true
	case "device.files.transfer":
		return "device", "transfer", true
	}
	capability, operation, cut := strings.Cut(id, ".")
	if !cut || capability == "" || operation == "" || strings.Contains(operation, ".") {
		return "", "", false
	}
	return capability, operation, true
}

// RemoteKnown builds the Admit table for the remote negotiate route.
// Only remoteAllow operations are accepted; notRemote stays unknown_operation.
func RemoteKnown(ids []string) map[[2]string]bool {
	known := map[[2]string]bool{}
	for _, id := range ids {
		capability, operation, ok := RemoteAllowPair(id)
		if !ok {
			continue
		}
		known[[2]string{capability, operation}] = true
	}
	return known
}
