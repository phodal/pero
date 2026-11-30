package openai

import (
	"bytes"
	"context"
	"crypto/hmac"
	"crypto/sha256"
	"encoding/base64"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net/http"
	"time"

	"github.com/phodal/pero/harness/go/harness"
	"github.com/phodal/pero/harness/go/media"
	"github.com/phodal/pero/harness/go/providers/messages"
)

// pumpMessages uses the same HTTP transport, auditing and cancellation
// context as the other explicit provider protocols. The Messages decoder,
// rather than the Chat [DONE] wrapper, owns terminal validation.
func (a *Adapter) pumpMessages(ctx context.Context, payload []byte, route messages.ReplayRoute, fallback *messagesFilesRetry, out chan<- openAIStreamEvent) {
	defer close(out)
	send := func(event openAIStreamEvent) error {
		select {
		case out <- event:
			return nil
		case <-ctx.Done():
			return ctx.Err()
		}
	}
	var response *http.Response
	var err error
	var files []messagesFileUse
	if fallback != nil {
		files = fallback.files
	}
	for {
		post, err := http.NewRequestWithContext(ctx, http.MethodPost, a.messagesURL, bytes.NewReader(payload))
		if err != nil {
			_ = send(openAIStreamEvent{err: harness.NewProviderError("messages adapter: cannot prepare HTTP request", "INVALID_REQUEST", nil), decoded: true})
			return
		}
		post.Header.Set("Content-Type", "application/json")
		post.Header.Set("Accept", "text/event-stream")
		post.Header.Set("User-Agent", "pero-agent/0.1")
		post.Header.Set("X-API-Key", a.messagesKey)
		post.Header.Set("Anthropic-Version", "2023-06-01")
		if len(files) != 0 {
			post.Header.Set("Anthropic-Beta", messagesFilesBeta)
		}
		response, err = a.messagesClient.Do(post)
		if err != nil {
			_ = send(openAIStreamEvent{err: err})
			return
		}

		if response.StatusCode < 200 || response.StatusCode >= 300 {
			var info struct {
				Error struct{ Type, Code, Message string }
			}
			decodeErr := json.NewDecoder(io.LimitReader(response.Body, 8192)).Decode(&info)
			_ = response.Body.Close()
			if len(files) != 0 && decodeErr == nil {
				stale := confirmedStaleMessagesIDs(response.StatusCode, info.Error.Type, info.Error.Code, info.Error.Message, files)
				if len(stale) != 0 {
					for _, id := range stale {
						a.messagesFiles.markStale(id)
					}
					if fallback != nil {
						payload, files, err = fallback.prepare(ctx, stale)
						if err != nil {
							_ = send(openAIStreamEvent{decoded: true, err: err})
							return
						}
						fallback = nil // never dispatch a third inference for stale IDs
						continue
					}
				}
			}
			status := response.StatusCode
			message := fmt.Sprintf("messages adapter: HTTP %d: %s", status, http.StatusText(status))
			code := httpErrorCode(status, info.Error.Type+" "+info.Error.Message)
			if len(files) != 0 && decodeErr == nil && code == "INVALID_REQUEST" && status == http.StatusBadRequest {
				if diagnosis := messagesFilesImageRejection(info.Error.Type, info.Error.Code, info.Error.Message, files); diagnosis != "" {
					message = diagnosis
				}
			}
			_ = send(openAIStreamEvent{decoded: true, err: harness.NewProviderErrorWithFailure(harness.ProviderFailure{
				Message: message,
				Code:    code, Status: status,
				ProviderRetryAfterMS: retryAfterMilliseconds(response.Header, time.Now()),
			}, nil)})
			return
		}
		break
	}
	defer response.Body.Close()
	emit := func(chunk harness.StreamChunk) error {
		return send(openAIStreamEvent{delta: &chunk})
	}
	var result harness.Completion
	if route.Scope == "" {
		result, err = messages.ReadStream(response.Body, emit)
	} else {
		result, err = messages.ReadSignedStream(response.Body, route, emit)
	}
	if err != nil {
		// Once a successful HTTP response starts, replay is not safe: it may
		// have consumed budget and emitted deltas. Never return a partial call.
		_ = send(openAIStreamEvent{decoded: true, err: harness.NewProviderError("messages adapter: incomplete or unsupported provider stream", harness.StreamClosedCode, nil)})
		return
	}
	_ = send(openAIStreamEvent{completion: &result})
}

// This durable identifier changes when the credential or exact endpoint
// changes, without exposing an unkeyed fingerprint of the API credential.
func messagesReplayScope(key []byte, endpoint, provider, credential string) string {
	mac := hmac.New(sha256.New, key)
	fmt.Fprintf(mac, "pero/deepseek-messages-replay/v1 %q %q %q", endpoint, provider, credential)
	return hex.EncodeToString(mac.Sum(nil))
}

var errMessagesImageBudget = errors.New("messages: request image budget exceeded")

// Resolve immutable local references or already held tool bytes, never paths
// or URLs. The same normalized raster is used for admission and wire sizing.
func resolveMessagesImage(ctx context.Context, store harness.AttachmentStore, block harness.ContentBlock) (messages.ImageSource, error) {
	var zero messages.ImageSource
	if err := ctx.Err(); err != nil {
		return zero, err
	}
	raw, mime := block.Data, block.MIMEType
	if block.Attachment != nil {
		if store == nil || len(raw) != 0 {
			return zero, fmt.Errorf("messages: invalid image attachment source")
		}
		stored, err := store.ReadImage(ctx, *block.Attachment)
		if err != nil {
			return zero, fmt.Errorf("messages: could not resolve the saved image")
		}
		raw, mime = stored.Data, stored.Ref.MediaType
	}
	data, normalized, err := media.NormalizeToolImage(raw, mime)
	if err != nil {
		return zero, fmt.Errorf("messages: invalid raster")
	}
	return messages.ImageSource{Type: "base64", MediaType: normalized, Data: data}, nil
}

type messagesImageLimits struct {
	files, inline int64
}

func (l messagesImageLimits) policy(files bool) media.ImageRequestOffloadPolicy {
	p := media.ImageRequestOffloadPolicy{MaxImages: harness.DefaultMaxImagesPerMessage, MaxBytes: l.inline, Representation: media.ImageRepresentationBase64}
	if files {
		p.MaxBytes, p.Representation = l.files, media.ImageRepresentationRaw
	}
	return p
}

func messagesImageEncoder(ctx context.Context, store harness.AttachmentStore, p media.ImageRequestOffloadPolicy, inlineSizes *[]int64) messages.ImageEncoder {
	remaining := p.MaxBytes
	return func(block harness.ContentBlock) (messages.ImageSource, error) {
		if len(*inlineSizes) >= p.MaxImages {
			return messages.ImageSource{}, errMessagesImageBudget
		}
		src, err := resolveMessagesImage(ctx, store, block)
		if err != nil {
			return messages.ImageSource{}, err
		}
		inline := int64(base64.StdEncoding.EncodedLen(len(src.Data)))
		size := inline
		if p.Representation == media.ImageRepresentationRaw {
			size = int64(len(src.Data))
		}
		if size > remaining {
			return messages.ImageSource{}, errMessagesImageBudget
		}
		remaining -= size
		*inlineSizes = append(*inlineSizes, inline)
		return src, nil
	}
}

func messagesImageOffloadRequired(ctx context.Context, request harness.GenerateRequest, p media.ImageRequestOffloadPolicy) error {
	p.ByteLength = func(block harness.ContentBlock) (int64, error) {
		src, err := resolveMessagesImage(ctx, request.Attachments, block)
		return int64(len(src.Data)), err
	}
	count, err := media.RequiredImageOffload(request.Messages, p)
	if ctx.Err() != nil {
		return ctx.Err()
	}
	if err != nil || count == 0 {
		return harness.NewProviderError("messages: could not account for request images", "INVALID_REQUEST", nil)
	}
	return harness.NewImageOffloadRequired(count)
}
