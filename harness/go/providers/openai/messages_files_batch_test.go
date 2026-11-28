package openai

import (
	"bytes"
	"context"
	"encoding/json"
	"fmt"
	"image/png"
	"io"
	"net/http"
	"net/http/httptest"
	"slices"
	"sync/atomic"
	"testing"
	"time"

	"github.com/phodal/pero/harness/go/harness"
)

func TestDeepSeekFilesBatchPreservesImageOrderAndFallsBackAtomically(t *testing.T) {
	for _, tc := range []struct {
		name  string
		limit int
		fail  bool
	}{
		{name: "default parallel"},
		{name: "atomic inline fallback", fail: true},
		{name: "configured serial", limit: 1},
	} {
		t.Run(tc.name, func(t *testing.T) {
			type post struct {
				width   int
				reply   chan bool
				stopped chan struct{}
			}
			posts := make(chan post, 8)
			requests := make(chan []byte, 2)
			var uploads, audits, serialReplies atomic.Int32
			server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
				if r.URL.Path == "/v1/files" {
					n := uploads.Add(1)
					if tc.limit == 1 && n > serialReplies.Load()+1 {
						t.Error("serial configuration allowed a second unresolved upload")
					}
					raw, err := fileBatchRaster(r)
					if err != nil {
						t.Error(err)
						w.WriteHeader(http.StatusBadRequest)
						return
					}
					cfg, err := png.DecodeConfig(bytes.NewReader(raw))
					if err != nil {
						t.Error(err)
						w.WriteHeader(http.StatusBadRequest)
						return
					}
					p := post{cfg.Width, make(chan bool, 1), make(chan struct{})}
					posts <- p
					defer close(p.stopped)
					select {
					case success := <-p.reply:
						if !success {
							w.WriteHeader(http.StatusServiceUnavailable)
							return
						}
						w.Header().Set("Content-Type", "application/json")
						_ = json.NewEncoder(w).Encode(map[string]any{
							"type": "file", "id": fmt.Sprintf("file-width-%d", cfg.Width), "created_at": time.Now(),
							"mime_type": "image/png", "size_bytes": len(raw),
						})
					case <-r.Context().Done():
					}
					return
				}
				body, err := io.ReadAll(r.Body)
				if err != nil {
					t.Error(err)
				}
				requests <- body
				w.Header().Set("Content-Type", "text/event-stream")
				event(w, `{"type":"message_start","message":{"usage":{"input_tokens":1}}}`)
				event(w, `{"type":"content_block_start","index":0,"content_block":{"type":"text","text":"Done"}}`)
				event(w, `{"type":"content_block_stop","index":0}`)
				event(w, `{"type":"message_delta","delta":{"stop_reason":"end_turn"}}`)
				event(w, `{"type":"message_stop"}`)
			}))
			defer server.Close()
			ctx, cancel := context.WithTimeout(t.Context(), 5*time.Second)
			defer cancel()
			wantUploads := 4
			if tc.fail {
				wantUploads = 3
			}
			a, err := New(Config{
				APIFormat: DeepSeekMessages, Endpoint: server.URL + "/v1/messages", APIKey: "synthetic", ProviderName: "fixture",
				Models:                 []ModelConfig{{ID: "vision", MaxTokens: 128, InputModalities: []string{"text", "image"}}},
				MessagesFilesDirectory: t.TempDir(), MessagesFilesKey: make([]byte, 32),
				MessagesFilesUploadConcurrency: tc.limit,
				MaxRequests:                    wantUploads + 1, BeforeHTTPAttempt: func() error { audits.Add(1); return nil },
			})
			if err != nil {
				t.Fatal(err)
			}
			var content []harness.ContentBlock
			for _, width := range []int{4, 5, 4, 6, 7} {
				content = append(content, harness.ContentBlock{
					Type: harness.BlockImage, MIMEType: "image/png", Data: ownedPNG(t, width, 4),
				})
			}
			result := make(chan error, 1)
			go func() {
				_, err := a.Generate(ctx, harness.GenerateRequest{Provider: "fixture", Model: "vision", Messages: []harness.Message{
					{Role: harness.RoleUser, Content: content},
				}}, nil)
				result <- err
			}()
			if tc.limit == 1 {
				for _, width := range []int{4, 5, 6, 7} {
					p := fileFixtureReceive(t, ctx, posts)
					if p.width != width {
						t.Fatalf("expected serial upload of width %d, got %d", width, p.width)
					}
					serialReplies.Add(1)
					p.reply <- true
				}
			} else {
				started := make(map[int]post)
				for range 3 {
					p := fileFixtureReceive(t, ctx, posts)
					started[p.width] = p
				}
				if len(started) != 3 || started[4].reply == nil || started[5].reply == nil || started[6].reply == nil || uploads.Load() != 3 {
					t.Fatal("first wave must contain the first three distinct rasters and no fourth POST")
				}
				if tc.fail {
					started[5].reply <- false
					fileFixtureReceive(t, ctx, started[4].stopped)
					fileFixtureReceive(t, ctx, started[6].stopped)
				} else {
					started[6].reply <- true
					next := fileFixtureReceive(t, ctx, posts)
					if next.width != 7 {
						t.Fatalf("expected fourth distinct raster, got %d", next.width)
					}
					next.reply <- true
					started[5].reply <- true
					started[4].reply <- true
				}
			}
			if err := fileFixtureReceive(t, ctx, result); err != nil {
				t.Fatal(err)
			}
			body := fileFixtureReceive(t, ctx, requests)
			var wire struct {
				Messages []struct {
					Content []struct {
						Source struct {
							Type   string
							FileID string `json:"file_id"`
						}
					}
				}
			}
			if err := json.Unmarshal(body, &wire); err != nil || len(wire.Messages) != 1 || len(wire.Messages[0].Content) != 5 {
				t.Fatalf("invalid inference image projection: %s (%v)", body, err)
			}
			var ids []string
			wantType := "file"
			if tc.fail {
				wantType = "base64"
			}
			for _, block := range wire.Messages[0].Content {
				if block.Source.Type != wantType {
					t.Fatalf("inference mixed Files and inline images: %s", body)
				}
				ids = append(ids, block.Source.FileID)
			}
			wantIDs := []string{"file-width-4", "file-width-5", "file-width-4", "file-width-6", "file-width-7"}
			if tc.fail {
				wantIDs = make([]string, 5)
			}
			if !slices.Equal(ids, wantIDs) || uploads.Load() != int32(wantUploads) ||
				audits.Load() != int32(wantUploads+1) || a.requests.Load() != int64(wantUploads+1) {
				t.Fatalf("got IDs %v, upload/audit/budget %d/%d/%d", ids, uploads.Load(), audits.Load(), a.requests.Load())
			}
		})
	}
}

func fileBatchRaster(r *http.Request) ([]byte, error) {
	reader, err := r.MultipartReader()
	if err != nil {
		return nil, err
	}
	part, err := reader.NextPart()
	if err != nil {
		return nil, err
	}
	raw, err := io.ReadAll(part)
	if err != nil {
		return nil, err
	}
	// Drain the request body before waiting on transport cancellation.
	_, err = io.Copy(io.Discard, r.Body)
	return raw, err
}

func TestDeepSeekFilesCooldownSkipsRequestsNotImages(t *testing.T) {
	f := messagesFiles{}
	f.finishUploadLocked(0, true)
	f.finishUploadLocked(0, true)
	f.finishUploadLocked(f.backoffVersion, true)
	for range 2 {
		request := &messagesFilesRequestAdmission{}
		for range 3 {
			if f.admitUploadLocked(request) {
				t.Fatal("every cache miss in a skipped request must remain skipped")
			}
		}
	}
	if !f.admitUploadLocked(&messagesFilesRequestAdmission{}) {
		t.Fatal("two skipped requests must exhaust a two-request cooldown")
	}
	version := f.backoffVersion
	f.finishUploadLocked(version, true)
	f.finishUploadLocked(version, false)
	if !f.admitUploadLocked(&messagesFilesRequestAdmission{}) {
		t.Fatal("an overlapping successful upload must clear cooldown")
	}
}
