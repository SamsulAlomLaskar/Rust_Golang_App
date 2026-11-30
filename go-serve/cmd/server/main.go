package main

import (
	"net/http"
	"log"
	"go-serve/internal/config"
	"go-serve/internal/handlers"
)

func main() {
	mux := http.NewServeMux()
	mux.HandleFunc("/serve", handlers.Serve)
	mux.HandleFunc("/", handlers.NotFound)

	log.Printf("go-serve listening on %s", config.PORT)
	log.Fatal(http.ListenAndServe(config.PORT, mux))
}