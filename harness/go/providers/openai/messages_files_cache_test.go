package openai

import (
	"context"
	"errors"
	"path/filepath"
	"testing"
	"time"

	"github.com/phodal/pero/harness/go/providers/messages"
)

func TestMessagesFileCacheContention(t *testing.T) {
	location := filepath.Join(t.TempDir(), "raster.json")
	owner, err := waitForMessagesFileLock(t.Context(), location+".lock")
	if err != nil {
		t.Fatal(err)
	}
	defer func() {
		if owner != nil {
			_ = owner.Close()
		}
	}()
	// Deliberately no client: a cache wait or hit must never dispatch a POST.
	adapter := &Adapter{maxRequests: 1, messagesFiles: &messagesFiles{root: filepath.Dir(location)}}

	t.Run("held lease times out without an HTTP attempt", func(t *testing.T) {
		ctx, cancel := context.WithTimeout(t.Context(), 80*time.Millisecond)
		defer cancel()
		_, attempted, err := adapter.fillMessagesFileCache(ctx, location, nil, messages.ImageSource{})
		if !errors.Is(err, context.DeadlineExceeded) || attempted || adapter.requests.Load() != 0 {
			t.Fatalf("held lease: err=%v attempted=%v budget=%d", err, attempted, adapter.requests.Load())
		}
	})

	want := messagesFileRecord{ID: "file-peer", Expires: time.Now().UTC().Add(48 * time.Hour)}
	writeMessagesFileRecord(location, want)
	if err := owner.Close(); err != nil {
		t.Fatal(err)
	}
	owner = nil
	t.Run("published receipt consumes no HTTP attempts", func(t *testing.T) {
		ctx, cancel := context.WithTimeout(t.Context(), time.Second)
		defer cancel()
		got, attempted, err := adapter.fillMessagesFileCache(ctx, location, nil, messages.ImageSource{})
		if err != nil || got.ID != want.ID || attempted || adapter.requests.Load() != 0 {
			t.Fatalf("receipt lookup: got=%+v err=%v attempted=%v budget=%d", got, err, attempted, adapter.requests.Load())
		}
	})
}
