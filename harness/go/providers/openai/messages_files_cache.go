package openai

import (
	"context"
	"errors"
	"os"
	"path/filepath"
	"slices"
	"time"

	"github.com/phodal/pero/harness/go/providers/messages"
)

func (f *messagesFiles) cachedRecord(location string, rejected []string, now time.Time) (messagesFileRecord, bool) {
	record := readMessagesFileRecord(location)
	return record, validMessagesFileID(record.ID) && record.Expires.After(now.Add(messagesFileRefreshMargin)) &&
		!record.Expires.After(now.Add(messagesFileLifetime)) && !slices.Contains(rejected, record.ID) && !f.isStale(record.ID)
}

// fillMessagesFileCache owns the cache miss from the second lookup through
// receipt publication. The return flag distinguishes HTTP timeouts from time
// spent waiting for a peer, which must not start the provider cooldown.
func (a *Adapter) fillMessagesFileCache(ctx context.Context, location string, rejected []string, src messages.ImageSource) (messagesFileRecord, bool, error) {
	f := a.messagesFiles
	lock, err := waitForMessagesFileLock(ctx, location+".lock")
	if err == nil {
		defer lock.Close()
	}
	if err := ctx.Err(); err != nil {
		return messagesFileRecord{}, false, err
	}
	// A read-only or unavailable cache must not break existing online use.
	// Without the lock, the same best-effort behavior as before applies.
	now := time.Now()
	if record, ok := f.cachedRecord(location, rejected, now); ok {
		return record, false, nil
	}
	if err := ctx.Err(); err != nil {
		return messagesFileRecord{}, false, err
	}
	if err := a.reserveHTTPRequest(); err != nil {
		return messagesFileRecord{}, false, err
	}
	record, err := a.uploadMessagesFile(ctx, src, now)
	if err != nil {
		return record, true, err
	}
	if ctx.Err() != nil {
		return record, true, ctx.Err()
	}
	if slices.Contains(rejected, record.ID) || f.isStale(record.ID) {
		return record, true, errors.New("messages: upload returned a previously rejected file ID")
	}
	writeMessagesFileRecord(location, record)
	return record, true, nil
}

// Keep the sidecar inode: unlink would allow a third process to lock a
// different inode while two processes still refer to the first one.
// Closing the descriptor (including process exit) releases the OS lock.
func waitForMessagesFileLock(ctx context.Context, path string) (*os.File, error) {
	if err := os.MkdirAll(filepath.Dir(path), 0700); err != nil {
		return nil, err
	}
	file, err := os.OpenFile(path, os.O_CREATE|os.O_RDWR, 0600)
	if err != nil {
		return nil, err
	}
	const pollInterval = 25 * time.Millisecond
	poll := time.NewTicker(pollInterval)
	defer poll.Stop()
	for ctx.Err() == nil {
		locked, err := tryMessagesFileLock(file)
		if locked {
			return file, nil
		}
		if err != nil {
			_ = file.Close()
			return nil, err
		}
		select {
		case <-ctx.Done():
		case <-poll.C:
		}
	}
	_ = file.Close()
	return nil, ctx.Err()
}
