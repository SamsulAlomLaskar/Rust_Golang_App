package handlers

import (
	"net/http"

	"go-serve/internal/httputil"
)

func NotFound(w http.ResponseWriter, r *http.Request) {
	httputil.WriteError(w, http.StatusNotFound, "Route not found.")
}