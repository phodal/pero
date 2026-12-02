package httpapi

import (
	"strings"
	"testing"
)

func TestNotebookSourcePinsPublishedRunFile(t *testing.T) {
	digest := strings.Repeat("a", 64)
	pin := notebookFilePin{"run", 2, "export", "file", 7, digest, digest}
	files := []artifactView{{ID: "export", RunID: "run", Generation: 2, Phase: "committed", ManifestDigest: "sha256:" + digest, Outcome: "partial", Files: []artifactFileView{{ID: "file", Path: "lab/results.json", Bytes: 7, SHA256: "sha256:" + digest}}}}
	ref, label, ok := pin.source("lab ~*+", "https://pero.example", files)
	if !ok || label != "results.json" || ref.ID != "run/export/file" || ref.Version != digest || !strings.Contains(ref.Locator, "#project=lab+%7E*%2B&generation=2&bytes=7&sha256="+digest+"&manifest="+digest) {
		t.Fatal(ref, label, ok)
	}
	for _, different := range []func(*notebookFilePin){func(p *notebookFilePin) { p.RunID = "later" }, func(p *notebookFilePin) { p.Generation++ }, func(p *notebookFilePin) { p.FileID = "missing" }, func(p *notebookFilePin) { p.Bytes++ }, func(p *notebookFilePin) { p.SHA256 = "" }, func(p *notebookFilePin) { p.Manifest = "" }} {
		changed := pin
		different(&changed)
		if _, _, ok := changed.source("lab", "https://pero.example", files); ok {
			t.Fatal("accepted changed file pin", changed)
		}
	}
}
