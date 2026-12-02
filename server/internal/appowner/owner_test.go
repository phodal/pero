package appowner

import (
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"testing"
)

func TestBoundAppOperations(t *testing.T) {
	target := httptest.NewServer(http.HandlerFunc(func(http.ResponseWriter, *http.Request) {
		t.Error("App owner redirected a credential to another backend")
	}))
	defer target.Close()
	backend := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Header.Get("X-Pero-App-Token") != "local-test-secret" {
			t.Error("missing Host credential")
		}
		switch r.URL.Path {
		case "/internal/research-read":
			if r.Header.Get("X-Pero-Research-Internal") != "1" {
				t.Error("missing internal scope")
			}
			_, _ = io.WriteString(w, `{"ok":true}`)
		case "/api/old":
			w.Header().Set("Location", target.URL+"/api/destination")
			w.WriteHeader(http.StatusTemporaryRedirect)
			_, _ = io.WriteString(w, `{"moved":true}`)
		default:
			t.Errorf("unexpected path %s", r.URL.Path)
		}
	}))
	defer backend.Close()
	file := filepath.Join(t.TempDir(), "token")
	if err := os.WriteFile(file, []byte("local-test-secret\n"), 0600); err != nil {
		t.Fatal(err)
	}
	owner, err := Open(Binding{Origin: backend.URL, TokenFile: file})
	if err != nil {
		t.Fatal(err)
	}
	status, data, err := owner.Post(t.Context(), "/internal/research-read", "application/json", []byte("{}"))
	if err != nil || status != 200 || string(data) != `{"ok":true}` {
		t.Fatalf("read %d %s %v", status, data, err)
	}
	status, _, err = owner.Post(t.Context(), "/api/old", "application/json", nil)
	if err != nil || status != 307 {
		t.Fatalf("redirect %d %v", status, err)
	}
}
