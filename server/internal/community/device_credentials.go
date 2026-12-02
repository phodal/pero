package community

import (
	"net/http"

	"github.com/phodal/pero/server/internal/store"
)

func (s *server) connectedDevices(w http.ResponseWriter, r *http.Request) {
	session, err := s.session(r)
	if err != nil {
		s.fail(w, r, err)
		return
	}
	if session == nil || session.ID == 0 {
		s.fail(w, r, store.ErrForbidden)
		return
	}
	devices, err := s.db.DeviceCredentials(r.Context(), session.ID)
	if err != nil {
		s.fail(w, r, err)
		return
	}
	s.render(w, r, http.StatusOK, page{Title: "已连接设备", View: "devices", Devices: devices, Session: session})
}

func (s *server) revokeDevice(w http.ResponseWriter, r *http.Request) {
	session, ok := s.form(w, r, false)
	if !ok {
		return
	}
	if err := s.db.RevokeDeviceCredential(r.Context(), session.ID, r.PathValue("device")); err != nil {
		s.fail(w, r, err)
		return
	}
	http.Redirect(w, r, "/my/devices", http.StatusSeeOther)
}
