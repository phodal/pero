package openai

import (
	"bytes"
	"context"
	"crypto/rand"
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"image"
	"io"
	"mime/multipart"
	"net/http"
	"net/textproto"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"
	"sync"
	"time"

	"github.com/phodal/pero/harness/go/providers/messages"
)

const messagesFilesBeta = "files-api-2025-04-14"
const messagesFileRefreshMargin = time.Hour
const messagesFileLifetime = 7 * 24 * time.Hour
const defaultMessagesFilesUploadTimeout = 20 * time.Second
const maxMessagesFileRecord = 4096
const maxMessagesFilesBackoff = 8
const maxMessagesFilesUploadConcurrency = 3

type messagesFiles struct {
	client            *http.Client
	url, root         string
	reclaim           bool
	uploadConcurrency int
	uploadTimeout     time.Duration

	mu                                sync.Mutex
	uploads                           map[[32]byte]*messagesFileUpload
	backoffVersion                    uint64
	backoffInterval, backoffRemaining int
}

// The adapter lock protects one cooldown decision across an inference's
// workers. Rejected IDs are immutable and also exclude cache hits when the
// durable marker could not be written.
type messagesFilesRequestAdmission struct {
	decided, allowed bool
	rejected         []string
}

func (f *messagesFiles) admitUploadLocked(request *messagesFilesRequestAdmission) bool {
	if !request.decided {
		request.decided = true
		if f.backoffRemaining > 0 {
			f.backoffRemaining--
		} else {
			request.allowed = true
		}
	}
	return request.allowed
}

func (f *messagesFiles) finishUploadLocked(version uint64, timeout bool) {
	if timeout && version != f.backoffVersion && f.backoffInterval != 0 {
		return // overlapping timeouts share an interval until a success resets it
	}
	f.backoffVersion++
	if timeout {
		f.backoffInterval = min(maxMessagesFilesBackoff, max(1, 2*f.backoffInterval))
		f.backoffRemaining = f.backoffInterval
	} else {
		f.backoffInterval, f.backoffRemaining = 0, 0
	}
}

type messagesFileRecord struct {
	ID       string    `json:"id"`
	Expires  time.Time `json:"expires"`
	Filename string    `json:"filename,omitempty"`
}

type messagesFileUse struct {
	id    string
	image messages.ImageOccurrence
}

type messagesFilesRetry struct {
	files   []messagesFileUse
	prepare func(context.Context, []string) ([]byte, []messagesFileUse, error)
}

func (a *Adapter) preferMessagesFiles(ctx context.Context, wire *messages.Request, rejected []string, onResolved func()) ([]messagesFileUse, func()) {
	var used []messagesFileUse
	restore := wire.PreferFiles(func(sources []messages.ImageOccurrence) []string {
		type distinctImage struct {
			digest [32]byte
			source messages.ImageSource
		}
		var distinct []distinctImage
		index := make(map[[32]byte]int)
		occurrences := make([]int, len(sources))
		for i, occurrence := range sources {
			src := occurrence.Source
			if ctx.Err() != nil {
				return nil
			}
			// Hash the exact wire raster and its media type. The adapter
			// already scopes the cache to an endpoint and credential.
			hash := sha256.New()
			hash.Write([]byte(src.MediaType))
			hash.Write([]byte{0})
			hash.Write(src.Data)
			var digest [32]byte
			copy(digest[:], hash.Sum(nil))
			slot, exists := index[digest]
			if !exists {
				slot = len(distinct)
				index[digest] = slot
				distinct = append(distinct, distinctImage{digest, src})
			}
			occurrences[i] = slot
		}
		batch, cancel := context.WithCancel(ctx)
		defer cancel()
		var workers sync.WaitGroup
		admission := messagesFilesRequestAdmission{rejected: rejected}
		resolved := make([]string, len(distinct))
		pending := make(chan int)
		for range min(a.messagesFiles.uploadConcurrency, len(distinct)) {
			workers.Go(func() {
				for i := range pending {
					image := distinct[i]
					record, err := a.resolveMessagesFile(batch, &admission, image.digest, image.source)
					if err != nil {
						cancel()
						return
					}
					resolved[i] = record.ID
					if onResolved != nil {
						onResolved()
					}
				}
			})
		}
	dispatch:
		for i := range distinct {
			select {
			case pending <- i:
			case <-batch.Done():
				break dispatch
			}
		}
		close(pending)
		workers.Wait()
		if batch.Err() != nil {
			return nil
		}

		ids := make([]string, len(occurrences))
		for i, slot := range occurrences {
			ids[i] = resolved[slot]
			used = append(used, messagesFileUse{ids[i], sources[i]})
		}
		return ids
	})
	return used, restore
}

// An upload belongs to its adapter (route and credentials), not to whichever
// inference first needed the raster. The last departing waiter owns abort.
type messagesFileUpload struct {
	done    chan struct{}
	cancel  context.CancelFunc
	waiters int
	record  messagesFileRecord
	err     error
}

func (a *Adapter) resolveMessagesFile(ctx context.Context, request *messagesFilesRequestAdmission, digest [32]byte, src messages.ImageSource) (messagesFileRecord, error) {
	var zero messagesFileRecord
	f := a.messagesFiles
	location := filepath.Join(f.root, hex.EncodeToString(digest[:])+".json")
	f.mu.Lock()
	if err := ctx.Err(); err != nil {
		f.mu.Unlock()
		return zero, err
	}
	now := time.Now()
	record := readMessagesFileRecord(location)
	if validMessagesFileID(record.ID) && record.Expires.After(now.Add(messagesFileRefreshMargin)) &&
		!record.Expires.After(now.Add(messagesFileLifetime)) && !slices.Contains(request.rejected, record.ID) && !f.isStale(record.ID) {
		f.mu.Unlock()
		return record, nil
	}
	if !f.admitUploadLocked(request) {
		f.mu.Unlock()
		return zero, errors.New("messages: Files upload skipped after timeout")
	}
	op := f.uploads[digest]
	if op == nil {
		version := f.backoffVersion
		if err := a.reserveHTTPRequest(); err != nil {
			f.mu.Unlock()
			return zero, err
		}
		// The worker has reached this raster. Its shared deadline starts
		// here, not while it was queued behind other images. Joiners inherit
		// this operation's remaining time; their own context can exit earlier.
		uploadCtx, cancel := context.WithTimeout(context.Background(), f.uploadTimeout)
		op = &messagesFileUpload{done: make(chan struct{}), cancel: cancel}
		if f.uploads == nil {
			f.uploads = make(map[[32]byte]*messagesFileUpload)
		}
		f.uploads[digest] = op
		go func() {
			defer cancel()
			record, err := a.uploadMessagesFile(uploadCtx, src, now)
			f.mu.Lock()
			defer f.mu.Unlock()
			if f.uploads[digest] == op {
				if err == nil && (slices.Contains(request.rejected, record.ID) || f.isStale(record.ID)) {
					err = errors.New("messages: upload returned a previously rejected file ID")
				}
				switch {
				case err == nil:
					f.finishUploadLocked(version, false)
					// A read-only or unavailable cache must not break online use.
					writeMessagesFileRecord(location, record)
				case errors.Is(err, context.DeadlineExceeded):
					f.finishUploadLocked(version, true)
				}
				delete(f.uploads, digest)
			}
			op.record, op.err = record, err
			close(op.done)
		}()
	}
	op.waiters++
	f.mu.Unlock()

	select {
	case <-op.done:
		if err := ctx.Err(); err != nil {
			return zero, err
		}
		// A shared upload may have been started by a request that never
		// received this rejection. Its result is not safe for our retry.
		if op.err == nil && slices.Contains(request.rejected, op.record.ID) {
			return zero, errors.New("messages: upload returned a previously rejected file ID")
		}
		return op.record, op.err
	case <-ctx.Done():
		f.mu.Lock()
		op.waiters--
		if op.waiters == 0 && f.uploads[digest] == op {
			delete(f.uploads, digest)
			op.cancel()
		}
		f.mu.Unlock()
		return zero, ctx.Err()
	}
}

// Tombstones are scoped to this endpoint and credential and name only the
// rejected ID. A newer cache entry installed by another writer is unaffected.
func (f *messagesFiles) staleMarker(id string) string {
	sum := sha256.Sum256([]byte(id))
	return filepath.Join(f.root, hex.EncodeToString(sum[:])+".stale")
}

func (f *messagesFiles) isStale(id string) bool {
	_, err := os.Stat(f.staleMarker(id))
	return err == nil
}

func (f *messagesFiles) markStale(id string) {
	if os.MkdirAll(f.root, 0700) != nil {
		return
	}
	if marker, err := os.OpenFile(f.staleMarker(id), os.O_CREATE|os.O_WRONLY, 0600); err == nil {
		_ = marker.Close()
	}
}

var staleFileReason = regexp.MustCompile(`(?i)\bfile(?:[_ -]?id)?\b[^\n]{0,120}(?:expired|not[ _-]found|deleted|does not exist|not created under)|(?:expired|missing|deleted)[^\n]{0,40}\bfile(?:[_ -]?id)?\b`)

// Recognize explicit clauses, not every ID that happens to appear in a stale
// response. A valid ID mentioned separately is not part of a rejected list.
const staleFileName = `["'\x60]?[\p{L}\p{N}_-]+["'\x60]?`
const staleFileSeparator = `[ \t]*,[ \t]*(?:and[ \t]+)?|[ \t]+and[ \t]+`
const staleFileNames = staleFileName + `(?:(?:` + staleFileSeparator + `)` + staleFileName + `)*`
const staleFileLabel = `files?(?:[_ -]?ids?)?`

var staleFileListSeparator = regexp.MustCompile(`(?i)` + staleFileSeparator)
var staleFileLists = [...]*regexp.Regexp{
	regexp.MustCompile(`(?i)^` + staleFileLabel + `\b[ \t]*:?[ \t]+(` + staleFileNames + `)[ \t]+(?:(?:is|are|was|were|has|have)[ \t]+)?(?:expired|deleted|missing|invalid|not[ _-]found|do(?:es)? not exist)\.?$`),
	regexp.MustCompile(`(?i)^(?:expired|deleted|missing|invalid)[ \t]+` + staleFileLabel + `\b[ \t]*:?[ \t]+(` + staleFileNames + `)\.?$`),
}

func confirmedStaleMessagesIDs(status int, kind, code, message string, used []messagesFileUse) []string {
	switch status {
	case http.StatusBadRequest, http.StatusNotFound, http.StatusGone:
	default:
		return nil
	}
	named := make(map[string]bool)
	for _, clause := range strings.FieldsFunc(message, func(r rune) bool { return r == ';' || r == '\n' }) {
		for _, pattern := range staleFileLists {
			if match := pattern.FindStringSubmatch(strings.TrimSpace(clause)); match != nil {
				for _, id := range staleFileListSeparator.Split(match[1], -1) {
					named[strings.Trim(id, "\"'\x60")] = true
				}
				break
			}
		}
	}
	explicit := len(named) != 0
	if !explicit {
		rejected := func(code string) bool {
			switch strings.ToLower(code) {
			case "file_not_found", "file_expired", "file_deleted", "invalid_file_id":
				return true
			}
			return false
		}
		if !rejected(kind) && !rejected(code) && !staleFileReason.MatchString(message) {
			return nil
		}
	}
	var found []string
	seen := make(map[string]bool)
	for _, file := range used {
		if seen[file.id] {
			continue
		}
		seen[file.id] = true
		if explicit {
			if named[file.id] {
				found = append(found, file.id)
			}
		} else if detailNamesMessagesFile(message, file.id) {
			// Preserve legacy single-ID provider prose, not ambiguous sets.
			if len(found) != 0 {
				return nil
			}
			found = append(found, file.id)
		}
	}
	return found
}

func detailNamesMessagesFile(detail, id string) bool {
	exact := regexp.MustCompile(`(?:^|[^\p{L}\p{N}_-])` + regexp.QuoteMeta(id) + `(?:$|[^\p{L}\p{N}_-])`)
	return exact.MatchString(detail)
}

var rejectedMessagesImage = regexp.MustCompile(`(?i)(?:unsupported|invalid|cannot read|failed to (?:decode|process)).{0,40}\bimage\b|\bimage\b.{0,40}(?:unsupported|invalid|cannot be decoded)`)

// Only use sanitized facts from the normalized wire raster. Provider text,
// attachment names, paths, file IDs and image data do not enter the error.
func messagesFilesImageRejection(kind, code, detail string, used []messagesFileUse) string {
	rejected := func(value string) bool {
		switch strings.ToLower(value) {
		case "invalid_image", "unsupported_image", "invalid_image_format", "image_decode_error":
			return true
		}
		return false
	}
	if !rejected(kind) && !rejected(code) && !rejectedMessagesImage.MatchString(detail) {
		return ""
	}
	matched := make([]messagesFileUse, 0, len(used))
	for _, file := range used {
		if detailNamesMessagesFile(detail, file.id) {
			matched = append(matched, file)
		}
	}
	label := "rejected normalized Files image"
	if len(matched) == 0 {
		matched = used
		if len(matched) > 1 {
			label = "rejected a normalized Files image; candidates"
		}
	}
	facts := make([]string, 0, len(matched))
	for _, file := range matched {
		occurrence := file.image
		format := occurrence.Source.MediaType
		if dimensions, _, err := image.DecodeConfig(bytes.NewReader(occurrence.Source.Data)); err == nil {
			format += fmt.Sprintf(", %dx%d", dimensions.Width, dimensions.Height)
		}
		facts = append(facts, fmt.Sprintf("message %d image %d (%s)", occurrence.Message, occurrence.Image, format))
	}
	return "messages adapter: " + label + ": " + strings.Join(facts, "; ")
}

func (f *messagesFiles) upload(ctx context.Context, key string, source messages.ImageSource, now time.Time) (messagesFileRecord, error) {
	var body bytes.Buffer
	var zero messagesFileRecord
	m := multipart.NewWriter(&body)
	header := make(textproto.MIMEHeader)
	filename := "image.png"
	if source.MediaType == "image/jpeg" {
		filename = "image.jpg"
	}
	if f.reclaim {
		var tag [16]byte
		if _, err := rand.Read(tag[:]); err != nil {
			return zero, err
		}
		filename = "pero-" + hex.EncodeToString(tag[:]) + "-" + filename
	}
	header.Set("Content-Disposition", `form-data; name="file"; filename="`+filename+`"`)
	header.Set("Content-Type", source.MediaType)
	part, err := m.CreatePart(header)
	if err != nil {
		return zero, err
	}
	if _, err := part.Write(source.Data); err != nil {
		return zero, err
	}
	if err := m.WriteField("expires_after[anchor]", "created_at"); err != nil {
		return zero, err
	}
	if err := m.WriteField("expires_after[seconds]", "604800"); err != nil {
		return zero, err
	}
	if err := m.Close(); err != nil {
		return zero, err
	}
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, f.url, &body)
	if err != nil {
		return zero, err
	}
	req.Header.Set("Content-Type", m.FormDataContentType())
	req.Header.Set("Accept", "application/json")
	req.Header.Set("X-API-Key", key)
	req.Header.Set("Anthropic-Version", "2023-06-01")
	req.Header.Set("Anthropic-Beta", messagesFilesBeta)
	req.Header.Set("User-Agent", "pero-agent/0.1")
	resp, err := f.client.Do(req)
	if err != nil {
		return zero, err
	}
	defer resp.Body.Close()
	if resp.StatusCode < 200 || resp.StatusCode >= 300 {
		return zero, messagesFilesUploadError(resp)
	}
	var uploaded struct {
		ID       string    `json:"id"`
		Type     string    `json:"type"`
		MIME     string    `json:"mime_type"`
		Bytes    int       `json:"size_bytes"`
		Created  time.Time `json:"created_at"`
		Filename string    `json:"filename"`
	}
	if err := json.NewDecoder(io.LimitReader(resp.Body, maxMessagesFileRecord)).Decode(&uploaded); err != nil {
		if errors.Is(err, context.DeadlineExceeded) || errors.Is(ctx.Err(), context.DeadlineExceeded) {
			return zero, context.DeadlineExceeded
		}
		return zero, errors.New("messages: invalid Files upload receipt")
	}
	if !validMessagesFileID(uploaded.ID) || uploaded.Type != "file" || uploaded.MIME != source.MediaType ||
		uploaded.Bytes != len(source.Data) || uploaded.Created.IsZero() || uploaded.Created.Before(now.Add(-time.Hour)) {
		return zero, errors.New("messages: invalid Files upload receipt")
	}
	expires := now.Add(messagesFileLifetime)
	if providerExpiry := uploaded.Created.Add(messagesFileLifetime); providerExpiry.Before(expires) {
		expires = providerExpiry
	}
	if f.reclaim && uploaded.Filename == filename && reclaimableMessagesID.MatchString(uploaded.ID) {
		writeMessagesFileRecord(f.ownedReceipt(uploaded.ID), messagesFileRecord{ID: uploaded.ID, Expires: expires, Filename: filename})
	}
	return messagesFileRecord{ID: uploaded.ID, Expires: expires}, nil
}

func validMessagesFileID(s string) bool {
	return s != "" && len(s) <= 512 && !strings.ContainsAny(s, " \r\n\t\x00")
}

func readMessagesFileRecord(path string) messagesFileRecord {
	f, err := os.Open(path)
	if err != nil {
		return messagesFileRecord{}
	}
	defer f.Close()
	var record messagesFileRecord
	if json.NewDecoder(io.LimitReader(f, maxMessagesFileRecord)).Decode(&record) != nil {
		return messagesFileRecord{}
	}
	return record
}

func writeMessagesFileRecord(path string, record messagesFileRecord) {
	dir := filepath.Dir(path)
	if os.MkdirAll(dir, 0700) != nil {
		return
	}
	f, err := os.CreateTemp(dir, ".upload-*")
	if err != nil {
		return
	}
	defer os.Remove(f.Name())
	encodeErr := json.NewEncoder(f).Encode(record)
	closeErr := f.Close()
	if encodeErr == nil && closeErr == nil {
		_ = os.Rename(f.Name(), path)
	}
}
