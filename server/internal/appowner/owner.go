// Package appowner connects the control plane to explicitly configured App backends.
package appowner

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"io"
	"net"
	"net/http"
	"net/url"
	"os"
	"path/filepath"
	"strings"
)

type Binding struct {
	Origin    string `json:"origin"`
	TokenFile string `json:"token_file"`
}

type Owner struct{ origin, token string }

func Open(binding Binding) (Owner, error) {
	u, err := url.Parse(binding.Origin)
	if err != nil || u.Host == "" || u.User != nil || u.RawQuery != "" || u.Fragment != "" || (u.Path != "" && u.Path != "/") || !filepath.IsAbs(binding.TokenFile) {
		return Owner{}, errors.New("invalid App owner binding")
	}
	local := u.Hostname() == "localhost" || net.ParseIP(u.Hostname()).IsLoopback()
	if u.Scheme != "https" && !(local && u.Scheme == "http") {
		return Owner{}, errors.New("App owner requires HTTPS or loopback HTTP")
	}
	raw, err := os.ReadFile(binding.TokenFile)
	if err != nil {
		return Owner{}, err
	}
	token := strings.TrimSpace(string(raw))
	if token == "" || strings.ContainsAny(token, "\r\n") {
		return Owner{}, errors.New("invalid App owner credentials")
	}
	return Owner{origin: u.Scheme + "://" + u.Host, token: token}, nil
}

func (o Owner) Origin() string { return o.origin }

// Post sends an App operation chosen by the control plane. Redirects cannot
// carry the Host credential to a different service.
func (o Owner) Post(ctx context.Context, path, media string, body []byte) (int, []byte, error) {
	internal := strings.HasPrefix(path, "/internal/research-")
	if !internal && !strings.HasPrefix(path, "/api/") {
		return 0, nil, errors.New("invalid App operation")
	}
	req, err := http.NewRequestWithContext(ctx, http.MethodPost, o.origin+path, bytes.NewReader(body))
	if err != nil {
		return 0, nil, err
	}
	req.Header.Set("X-Pero-App-Token", o.token)
	if internal {
		req.Header.Set("X-Pero-Research-Internal", "1")
	}
	req.Header.Set("Content-Type", media)
	client := http.Client{CheckRedirect: func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse }}
	response, err := client.Do(req)
	if err != nil {
		return 0, nil, err
	}
	defer response.Body.Close()
	const limit = 4 << 20
	raw, err := io.ReadAll(io.LimitReader(response.Body, limit+1))
	if err != nil {
		return 0, nil, err
	}
	if len(raw) > limit || !json.Valid(raw) {
		return 0, nil, errors.New("invalid App owner response")
	}
	return response.StatusCode, raw, nil
}
