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
	"os"
	"path/filepath"
	"runtime"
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

func TestDeepSeekFilesDeadlineBelongsToEachRaster(t *testing.T) {
	const timeout = 450 * time.Millisecond
	for _, scenario := range []string{"serial queue", "slow upload", "overlong Retry-After", "caller cancellation"} {
		t.Run(scenario, func(t *testing.T) {
			var uploads, attempts atomic.Int32
			arrived := make(chan struct{})
			inferences := make(chan []byte, 2)
			server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
				if r.URL.Path == "/v1/files" {
					n := uploads.Add(1)
					raw, err := fileBatchRaster(r)
					if err != nil {
						t.Error(err)
						w.WriteHeader(http.StatusBadRequest)
						return
					}
					switch {
					case scenario == "serial queue":
						// Both uploads fit separately, but cannot fit in one window.
						timer := time.NewTimer(275 * time.Millisecond)
						defer timer.Stop()
						select {
						case <-timer.C:
						case <-r.Context().Done():
							return
						}
					case n == 1 && (scenario == "slow upload" || scenario == "caller cancellation"):
						close(arrived)
						<-r.Context().Done()
						return
					case n == 1 && scenario == "overlong Retry-After":
						w.Header().Set("Retry-After", "10")
						w.WriteHeader(http.StatusTooManyRequests)
						return
					}
					w.Header().Set("Content-Type", "application/json")
					_ = json.NewEncoder(w).Encode(map[string]any{
						"type": "file", "id": fmt.Sprintf("file-deadline-%d", n), "created_at": time.Now(),
						"mime_type": "image/png", "size_bytes": len(raw),
					})
					return
				}
				body, err := io.ReadAll(r.Body)
				if err != nil {
					t.Error(err)
				}
				inferences <- body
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
			wantUploads, wantModels := int32(2), int32(1)
			if scenario == "slow upload" {
				wantUploads, wantModels = 1, 2
			} else if scenario == "overlong Retry-After" {
				wantModels = 2
			}
			a, err := New(Config{
				APIFormat: DeepSeekMessages, Endpoint: server.URL + "/v1/messages", APIKey: "synthetic", ProviderName: "fixture",
				Models:                 []ModelConfig{{ID: "vision", MaxTokens: 128, InputModalities: []string{"text", "image"}}},
				MessagesFilesDirectory: t.TempDir(), MessagesFilesKey: make([]byte, 32),
				MessagesFilesUploadConcurrency: 1, MaxRequests: int(wantUploads + wantModels),
				BeforeHTTPAttempt: func() error { attempts.Add(1); return nil },
			})
			if err != nil {
				t.Fatal(err)
			}
			a.messagesFiles.uploadTimeout = timeout
			var images []harness.ContentBlock
			widths := []int{4}
			if scenario == "serial queue" {
				widths = append(widths, 5)
			}
			for _, width := range widths {
				images = append(images, harness.ContentBlock{Type: harness.BlockImage, MIMEType: "image/png", Data: ownedPNG(t, width, 4)})
			}
			req := harness.GenerateRequest{Provider: "fixture", Model: "vision",
				Messages: []harness.Message{{Role: harness.RoleUser, Content: images}}}
			prompt := func() []byte {
				t.Helper()
				if _, err := a.Generate(ctx, req, nil); err != nil {
					t.Fatal(err)
				}
				return fileFixtureReceive(t, ctx, inferences)
			}
			switch scenario {
			case "serial queue":
				body := prompt()
				first := bytes.Index(body, []byte("file-deadline-1"))
				second := bytes.Index(body, []byte("file-deadline-2"))
				if first < 0 || second <= first {
					t.Fatalf("serial queue did not preserve both uploaded IDs in order: %s", body)
				}
			case "slow upload", "overlong Retry-After":
				if body := prompt(); !bytes.Contains(body, []byte(`"type":"base64"`)) {
					t.Fatalf("first request did not fall back: %s", body)
				}
				want := "file-deadline-2"
				if scenario == "slow upload" {
					want = `"type":"base64"`
				}
				if body := prompt(); !bytes.Contains(body, []byte(want)) {
					t.Fatalf("unexpected cooldown behavior: %s", body)
				}
			case "caller cancellation":
				caller, stop := context.WithCancel(ctx)
				defer stop()
				done := make(chan error, 1)
				go func() {
					_, err := a.Generate(caller, req, nil)
					done <- err
				}()
				fileFixtureReceive(t, ctx, arrived)
				stop()
				if err := fileFixtureReceive(t, ctx, done); err != context.Canceled {
					t.Fatalf("caller cancellation was not preserved: %v", err)
				}
				if body := prompt(); !bytes.Contains(body, []byte("file-deadline-2")) {
					t.Fatalf("caller cancellation started cooldown: %s", body)
				}
			}
			if uploads.Load() != wantUploads || attempts.Load() != wantUploads+wantModels ||
				a.requests.Load() != int64(attempts.Load()) {
				t.Fatalf("upload/audit/budget %d/%d/%d; want %d uploads and %d inference attempts",
					uploads.Load(), attempts.Load(), a.requests.Load(), wantUploads, wantModels)
			}
		})
	}
}

func TestDeepSeekFilesReportsRejectedNormalizedOccurrences(t *testing.T) {
	for _, tc := range []struct {
		name, providerDetail, providerCode, want string
	}{
		{"exact ID", "failed to decode image (file-width-5)", "", "rejected normalized Files image: message 3 image 1 (image/png, 5x4)"},
		{"same raster in two places", "invalid image file-width-4", "", "rejected normalized Files image: message 1 image 1 (image/png, 4x4); message 3 image 2 (image/png, 4x4)"},
		{"not an exact ID", "file-width-5-extra was rejected", "image_decode_error", "rejected a normalized Files image; candidates: message 1 image 1 (image/png, 4x4); message 3 image 1 (image/png, 5x4); message 3 image 2 (image/png, 4x4)"},
		{"unrelated rejection", "unrelated request shape", "", "HTTP 400: Bad Request"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			var uploads, inference, audits atomic.Int32
			server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
				w.Header().Set("Content-Type", "application/json")
				if r.URL.Path == "/v1/files" {
					uploads.Add(1)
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
					_ = json.NewEncoder(w).Encode(map[string]any{
						"type": "file", "id": fmt.Sprintf("file-width-%d", cfg.Width), "created_at": time.Now(),
						"mime_type": "image/png", "size_bytes": len(raw),
					})
					return
				}
				inference.Add(1)
				w.WriteHeader(http.StatusBadRequest)
				_ = json.NewEncoder(w).Encode(map[string]any{"error": map[string]string{
					"type": "invalid_request_error", "code": tc.providerCode,
					"message": tc.providerDetail + " [private-provider-marker]",
				}})
			}))
			defer server.Close()
			a, err := New(Config{
				APIFormat: DeepSeekMessages, Endpoint: server.URL + "/v1/messages", APIKey: "synthetic", ProviderName: "fixture",
				Models:                 []ModelConfig{{ID: "vision", MaxTokens: 128, InputModalities: []string{"text", "image"}}},
				MessagesFilesDirectory: t.TempDir(), MessagesFilesKey: make([]byte, 32),
				MaxRequests: 3, BeforeHTTPAttempt: func() error { audits.Add(1); return nil },
			})
			if err != nil {
				t.Fatal(err)
			}
			red := harness.ContentBlock{Type: harness.BlockImage, MIMEType: "image/png", Data: ownedPNG(t, 4, 4)}
			blue := harness.ContentBlock{Type: harness.BlockImage, MIMEType: "image/png", Data: ownedPNG(t, 5, 4)}
			const callID = "fixture-call"
			ctx, cancel := context.WithTimeout(t.Context(), 5*time.Second)
			defer cancel()
			_, err = a.Generate(ctx, harness.GenerateRequest{Provider: "fixture", Model: "vision",
				Messages: []harness.Message{
					{Role: harness.RoleUser, Content: []harness.ContentBlock{red}},
					{Role: harness.RoleAssistant, Content: []harness.ContentBlock{
						{Type: harness.BlockToolCall, ToolCallID: callID, Name: "render", Arguments: json.RawMessage(`{}`)},
					}},
					{Role: harness.RoleTool, Content: []harness.ContentBlock{
						{Type: harness.BlockToolResult, ToolCallID: callID, Content: []harness.ContentBlock{blue, red}},
					}},
				}}, nil)
			failure := harness.ProviderFailureFromError(err)
			if failure.Code != "INVALID_REQUEST" || failure.Status != http.StatusBadRequest ||
				failure.Message != "messages adapter: "+tc.want {
				t.Fatalf("unexpected normalized raster diagnostic: %+v (%v)", failure, err)
			}
			if uploads.Load() != 2 || inference.Load() != 1 || audits.Load() != 3 || a.requests.Load() != 3 {
				t.Fatalf("diagnostic changed upload, inference, audit or attempt count: %d/%d/%d/%d",
					uploads.Load(), inference.Load(), audits.Load(), a.requests.Load())
			}
		})
	}
}

func TestDeepSeekFilesRefreshesNamedRasterBeforeOffloading(t *testing.T) {
	for _, tc := range []struct {
		name                                                string
		budget, uploads, posts                              int
		multiple, repeatReject, markerBlocked, echoRejected bool
	}{
		{"fresh ID preserves all three", 3, 1, 2, false, false, false, false},
		{"last slot is reserved for inference", 2, 0, 1, false, false, false, false},
		{"refresh failed", 3, 1, 1, false, false, false, false},
		{"fresh ID rejected again", 5, 1, 2, false, true, false, false},
		{"two stale IDs preserve repeated raster and stable order", 4, 2, 2, true, false, false, false},
		{"two fresh IDs rejected again without a third inference", 7, 2, 2, true, true, false, false},
		{"marker writes fail for two readable receipts", 4, 2, 2, true, false, true, false},
		{"upload echoes rejected ID without a durable marker", 3, 1, 1, false, false, true, true},
	} {
		t.Run(tc.name, func(t *testing.T) {
			var uploads, prompts, audits atomic.Int32
			var refresh atomic.Bool
			oldIDs := map[int]string{4: "file-old-4", 5: "file-old-5", 6: "file-old-6"}
			if tc.multiple {
				oldIDs[4] = "file-old-5-prefix" // longer ID with a shared exact prefix
			}
			widths := []int{4, 5, 6}
			if tc.multiple {
				widths = append(widths, 5)
			}
			staleWidth := func(width int) bool { return width == 5 || (tc.multiple && width == 6) }
			server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
				if r.URL.Path == "/v1/files" {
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
					id := oldIDs[cfg.Width]
					if refresh.Load() {
						uploads.Add(1)
						if !staleWidth(cfg.Width) {
							t.Errorf("unrelated cached raster was uploaded: %d", cfg.Width)
						}
						if tc.name == "refresh failed" {
							w.WriteHeader(http.StatusServiceUnavailable)
							return
						}
						if !tc.echoRejected {
							id = fmt.Sprintf("file-fresh-%d", cfg.Width)
						}
					}
					w.Header().Set("Content-Type", "application/json")
					_ = json.NewEncoder(w).Encode(map[string]any{
						"type": "file", "id": id, "created_at": time.Now(),
						"mime_type": "image/png", "size_bytes": len(raw),
					})
					return
				}
				var body struct {
					Messages []struct {
						Content []struct {
							Type   string
							Source struct {
								Type   string
								FileID string `json:"file_id"`
							}
						}
					}
				}
				if err := json.NewDecoder(r.Body).Decode(&body); err != nil {
					t.Error(err)
					w.WriteHeader(http.StatusBadRequest)
					return
				}
				var seen []string
				for _, msg := range body.Messages {
					for _, block := range msg.Content {
						if block.Type == "image" {
							seen = append(seen, block.Source.FileID)
						}
					}
				}
				var want []string
				for _, width := range widths {
					want = append(want, oldIDs[width])
				}
				if refresh.Load() {
					n := prompts.Add(1)
					if n == 2 {
						for i, width := range widths {
							if staleWidth(width) {
								want[i] = fmt.Sprintf("file-fresh-%d", width)
							}
						}
					}
					if !slices.Equal(seen, want) || r.Header.Get("Anthropic-Beta") != messagesFilesBeta {
						t.Errorf("inference %d: got %v, want %v", n, seen, want)
					}
					if n == 1 || tc.repeatReject {
						w.Header().Set("Content-Type", "application/json")
						w.WriteHeader(http.StatusBadRequest)
						rejection := "file ID " + want[1] + " expired"
						if tc.multiple {
							rejection = fmt.Sprintf("file IDs %q, %q and %q have expired; file ID %s is valid", want[1], want[2], "file-not-in-request", want[0])
						}
						_ = json.NewEncoder(w).Encode(map[string]any{"error": map[string]string{
							"type": "file_expired", "message": rejection,
						}})
						return
					}
				}
				w.Header().Set("Content-Type", "text/event-stream")
				event(w, `{"type":"message_start","message":{"usage":{"input_tokens":1}}}`)
				event(w, `{"type":"content_block_start","index":0,"content_block":{"type":"text","text":"Done"}}`)
				event(w, `{"type":"content_block_stop","index":0}`)
				event(w, `{"type":"message_delta","delta":{"stop_reason":"end_turn"}}`)
				event(w, `{"type":"message_stop"}`)
			}))
			defer server.Close()

			cfg := Config{
				APIFormat: DeepSeekMessages, Endpoint: server.URL + "/v1/messages", APIKey: "synthetic", ProviderName: "fixture",
				Models:                 []ModelConfig{{ID: "vision", MaxTokens: 128, InputModalities: []string{"text", "image"}}},
				MessagesFilesDirectory: t.TempDir(), MessagesFilesKey: make([]byte, 32),
			}
			ctx, cancel := context.WithTimeout(t.Context(), 5*time.Second)
			defer cancel()
			var images []harness.ContentBlock
			var encodedBytes int64
			for _, width := range widths {
				block := harness.ContentBlock{Type: harness.BlockImage, MIMEType: "image/png", Data: ownedPNG(t, width, 4)}
				source, err := resolveMessagesImage(ctx, nil, block)
				if err != nil {
					t.Fatal(err)
				}
				encodedBytes += int64((len(source.Data) + 2) / 3 * 4)
				images = append(images, block)
			}
			req := harness.GenerateRequest{Provider: "fixture", Model: "vision",
				Messages: []harness.Message{{Role: harness.RoleUser, Content: images}}}
			seed, err := New(cfg)
			if err != nil {
				t.Fatal(err)
			}
			if _, err := seed.Generate(ctx, req, nil); err != nil {
				t.Fatal(err)
			}
			if tc.markerBlocked {
				for _, width := range []int{5, 6} {
					if !staleWidth(width) {
						continue
					}
					marker := seed.messagesFiles.staleMarker(oldIDs[width])
					// A missing parent makes both Stat and OpenFile(O_CREATE)
					// fail deterministically while the exact cache receipts
					// remain readable, independent of the runner's UID.
					if err := os.Symlink(filepath.Join(t.TempDir(), "missing", "marker"), marker); err != nil {
						if runtime.GOOS == "windows" {
							t.Skipf("runner cannot create the dangling marker link: %v", err)
						}
						t.Fatal(err)
					}
				}
			}
			refresh.Store(true)

			cfg.MaxRequests = tc.budget
			cfg.BeforeHTTPAttempt = func() error { audits.Add(1); return nil }
			a, err := New(cfg)
			if err != nil {
				t.Fatal(err)
			}
			a.messagesImageLimits.inline = encodedBytes - 1 // all three fit Files, not inline

			if tc.posts == 2 && !tc.repeatReject {
				h, err := harness.Boot(ctx, harness.Options{Adapter: a})
				if err != nil {
					t.Fatal(err)
				}
				t.Cleanup(func() { _ = h.Dispose(context.Background()); _ = h.Drain(context.Background()) })
				agent, err := h.Agents().Create(ctx, harness.AgentOptions{Provider: "fixture", Model: "vision", CWD: t.TempDir()})
				if err != nil {
					t.Fatal(err)
				}
				result, err := agent.Prompt(ctx, harness.Message{Content: images})
				if err != nil || result.Reason != harness.FinishStop {
					t.Fatalf("refresh could not preserve the input: %+v %v", result, err)
				}
				for _, entry := range agent.Session().Events() {
					if entry.Type == "image/offload" || entry.Type == "llm/retry" {
						t.Fatalf("refresh changed the journal with %s", entry.Type)
					}
				}
			} else {
				_, err := a.Generate(ctx, req, nil)
				failure := harness.ProviderFailureFromError(err)
				if tc.repeatReject {
					if failure.Status != http.StatusBadRequest || !a.messagesFiles.isStale("file-fresh-5") || a.messagesFiles.isStale("file-fresh-6") != tc.multiple {
						t.Fatalf("second rejection was not returned and invalidated: %+v", failure)
					}
				} else if failure.Code != harness.ImageOffloadRequiredCode || failure.OffloadImages == nil || *failure.OffloadImages != 1 {
					t.Fatalf("unsafe inline fallback was not rejected before HTTP: %+v", failure)
				}
			}
			wantAttempts := int64(tc.uploads + tc.posts)
			if uploads.Load() != int32(tc.uploads) || prompts.Load() != int32(tc.posts) ||
				int64(audits.Load()) != wantAttempts || a.requests.Load() != wantAttempts {
				t.Fatalf("upload/inference/audit/budget %d/%d/%d/%d", uploads.Load(), prompts.Load(), audits.Load(), a.requests.Load())
			}
			if a.messagesFiles.isStale(oldIDs[5]) == tc.markerBlocked || a.messagesFiles.isStale(oldIDs[4]) || a.messagesFiles.isStale(oldIDs[6]) != (tc.multiple && !tc.markerBlocked) || a.messagesFiles.isStale("file-not-in-request") {
				t.Fatal("stale recovery did not isolate exactly the named cached ID")
			}
		})
	}
}

// These delays are provider behavior under test, not synchronization between
// test actors. Each starts only when its corresponding HTTP request arrives.
func TestDeepSeekFilesRefreshIdleProgress(t *testing.T) {
	const idle = 500 * time.Millisecond
	const step = 320 * time.Millisecond
	for _, tc := range []struct {
		name, wantCode                                            string
		stallUpload, stallStream, emitBeforeStall, callerDeadline bool
	}{
		{name: "upload and SSE each progress within idle window"},
		{name: "upload stalls", stallUpload: true, wantCode: "TIMEOUT"},
		{name: "replacement produces no SSE", stallStream: true, wantCode: "TIMEOUT"},
		{name: "replacement stalls after SSE", stallStream: true, emitBeforeStall: true, wantCode: harness.StreamClosedCode},
		{name: "caller deadline remains authoritative", callerDeadline: true},
	} {
		t.Run(tc.name, func(t *testing.T) {
			var uploads, prompts atomic.Int32
			provider := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
				delay := func() bool {
					timer := time.NewTimer(step)
					defer timer.Stop()
					select {
					case <-timer.C:
						return true
					case <-r.Context().Done():
						return false
					}
				}
				switch r.URL.Path {
				case "/v1/files":
					n := uploads.Add(1)
					raw, err := fileBatchRaster(r)
					if err != nil {
						t.Error(err)
						w.WriteHeader(http.StatusBadRequest)
						return
					}
					if n == 2 {
						if tc.stallUpload {
							<-r.Context().Done()
							return
						}
						// Isolate stalls to the SSE phase. Testing both delayed
						// stages belongs to the progress and caller deadline cases.
						if !tc.stallStream && !delay() {
							return
						}
					}
					w.Header().Set("Content-Type", "application/json")
					_ = json.NewEncoder(w).Encode(map[string]any{"type": "file", "id": fmt.Sprintf("file-test-%d", n),
						"created_at": time.Now(), "mime_type": "image/png", "size_bytes": len(raw)})
				case "/v1/messages":
					n := prompts.Add(1)
					raw, _ := io.ReadAll(r.Body)
					if !bytes.Contains(raw, []byte(fmt.Sprintf(`"file_id":"file-test-%d"`, n))) {
						t.Errorf("attempt %d did not use the expected file ID", n)
					}
					if n == 1 {
						w.WriteHeader(http.StatusBadRequest)
						_, _ = io.WriteString(w, `{"error":{"type":"file_expired","message":"file ID file-test-1 expired"}}`)
						return
					}
					w.Header().Set("Content-Type", "text/event-stream")
					if tc.stallStream {
						if tc.emitBeforeStall {
							event(w, `{"type":"message_start","message":{"usage":{"input_tokens":1}}}`)
							w.(http.Flusher).Flush()
						}
						<-r.Context().Done()
						return
					}
					if !delay() {
						return
					}
					event(w, `{"type":"message_start","message":{"usage":{"input_tokens":1}}}`)
					event(w, `{"type":"content_block_start","index":0,"content_block":{"type":"text","text":"Done"}}`)
					event(w, `{"type":"content_block_stop","index":0}`)
					event(w, `{"type":"message_delta","delta":{"stop_reason":"end_turn"}}`)
					event(w, `{"type":"message_stop"}`)
				default:
					http.NotFound(w, r)
				}
			}))
			defer provider.Close()

			a, err := New(Config{
				APIFormat: DeepSeekMessages, Endpoint: provider.URL + "/v1/messages", APIKey: "synthetic", ProviderName: "fixture",
				Models:                 []ModelConfig{{ID: "vision", MaxTokens: 128, InputModalities: []string{"text", "image"}}},
				MessagesFilesDirectory: t.TempDir(), MessagesFilesKey: make([]byte, 32), StreamIdleTimeoutMS: idle.Milliseconds(),
			})
			if err != nil {
				t.Fatal(err)
			}
			req := harness.GenerateRequest{Provider: "fixture", Model: "vision", Messages: []harness.Message{
				{Role: harness.RoleUser, Content: []harness.ContentBlock{{Type: harness.BlockImage, MIMEType: "image/png", Data: ownedPNG(t, 4, 4)}}},
			}}
			deadline := 3 * time.Second
			if tc.callerDeadline {
				deadline = 560 * time.Millisecond
			}
			ctx, cancel := context.WithTimeout(t.Context(), deadline)
			defer cancel()
			result, err := a.Generate(ctx, req, nil)
			switch {
			case tc.callerDeadline:
				if err != context.DeadlineExceeded || ctx.Err() != context.DeadlineExceeded {
					t.Fatalf("caller deadline must win: %v (caller: %v)", err, ctx.Err())
				}
			case tc.wantCode != "":
				if err == nil || harness.ProviderFailureFromError(err).Code != tc.wantCode {
					t.Fatalf("want %s, got %v", tc.wantCode, err)
				}
			default:
				if err != nil || result.Finish != harness.FinishStop || len(result.Message.Content) != 1 || result.Message.Content[0].Text != "Done" {
					t.Fatalf("refresh progress did not preserve successful completion: %+v %v", result, err)
				}
			}
			wantPrompts := int32(2)
			if tc.stallUpload {
				wantPrompts = 1
			}
			if uploads.Load() != 2 || prompts.Load() != wantPrompts {
				t.Fatalf("got %d uploads and %d prompts; want 2 and %d", uploads.Load(), prompts.Load(), wantPrompts)
			}
		})
	}
}

func TestConfirmedStaleMessagesIDs(t *testing.T) {
	used := []messagesFileUse{{id: "file-A"}, {id: "file-A-long"}, {id: "file-B"}, {id: "file-A"}}
	for _, tc := range []struct {
		name, code, detail string
		status             int
		want               []string
	}{
		{"one matching list", "", "File IDs: 'file-A-long', file-B, and file-B have expired.", 400, []string{"file-A-long", "file-B"}},
		{"separate explicit clauses", "", "File ID file-B not found; invalid file ID: file-A", 404, []string{"file-A", "file-B"}},
		{"unknown stale ID plus valid used ID", "file_expired", "file ID file-elsewhere expired; file ID file-A is valid", 410, nil},
		{"named without individual qualification", "file_expired", "An ID expired. The request referenced file-A and file-B.", 400, nil},
		{"no named ID", "file_expired", "a file ID expired", 400, nil},
		{"a rate limit cannot invalidate IDs", "file_expired", "file IDs file-A and file-B expired", 429, nil},
		{"valid image format failure is not stale", "invalid_image", "file ID file-A contains an invalid image", 400, nil},
		{"legacy single ID provider prose", "file_not_found", "Violation in field input[3]: file-A", 404, []string{"file-A"}},
	} {
		t.Run(tc.name, func(t *testing.T) {
			if got := confirmedStaleMessagesIDs(tc.status, "", tc.code, tc.detail, used); !slices.Equal(got, tc.want) {
				t.Fatalf("stale IDs: got %v, want %v", got, tc.want)
			}
		})
	}
}
