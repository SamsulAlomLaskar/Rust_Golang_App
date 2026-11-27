package handlers

import (
	"errors"
	"log"
	"net/http"

	"go-serve/internal/config"
	"go-serve/internal/httputil"
	"go-serve/internal/storage"
)

func Serve(w http.ResponseWriter, r *http.Request) {
	if r.Method != http.MethodGet {
		httputil.WriteError(w, http.StatusMethodNotAllowed, "Method not allowed")
		return
	}

	data, err := storage.ReadPosts(config.FilePath)

	switch {
	case errors.Is(err, storage.ErrNotFound):
		httputil.WriteError(w, http.StatusNotFound, "Data file not found. Please call the Rust /fetch API first.")
	case errors.Is(err, storage.ErrInvalidJSON):
		httputil.WriteError(w, http.StatusInternalServerError, "Data file contains invalid JSON.")
	case err != nil:
		log.Printf("serve error: %v", err)
		httputil.WriteError(w, http.StatusInternalServerError, "Failed to read the file !.")
	default:
		httputil.WriteJSON(w, http.StatusOK, data)
	}
}