package httputil

import (
	"encoding/json"
	"net/http"
	"log"
)

// WriteJSON writes a raw, already-valid JSON payload. We can use it to send JSON responses to clients.
func WriteJSON(w http.ResponseWriter, status int, payload []byte){
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(status)

	if _, err := w.Write(payload); err != nil {
		log.Printf("Write error: %v", err)
	}
}

// WriteError writes {"error": "<message>"} with the given status.
func WriteError(w http.ResponseWriter, status int, message string) {
	body, err := json.Marshal(map[string]string{"error": message})

	if err != nil {
		log.Printf("encode error: %v", err)
		http.Error(w, message, status)
		return
	}

	WriteJSON(w, status, body)
}