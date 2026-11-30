//go:build !bazel

package httpapi

import (
	"fmt"
	"path/filepath"
)

func resolvePinnedNode(raw string) (string, error) {
	if filepath.IsAbs(raw) {
		return raw, nil
	}
	return "", fmt.Errorf("relative PERO_NODE requires Bazel runfiles")
}
