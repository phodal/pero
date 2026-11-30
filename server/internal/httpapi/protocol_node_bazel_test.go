//go:build bazel

package httpapi

import (
	"fmt"
	"path/filepath"

	"github.com/bazelbuild/rules_go/go/runfiles"
)

func resolvePinnedNode(raw string) (string, error) {
	if filepath.IsAbs(raw) {
		return raw, nil
	}
	path, err := runfiles.Rlocation(raw)
	if err != nil {
		return "", fmt.Errorf("runfiles: %w", err)
	}
	return path, nil
}
