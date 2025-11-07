.PHONY: dev package stop

dev:
	@echo "Starting development environment..."
	@echo "Note: This requires client-side UI setup (e.g., in client/src-ui)."
	cd infra && docker-compose up -d
	# The following command assumes a UI project in client/
	# cd client && npm install && npm run tauri dev

package:
	@echo "Packaging application..."
	# The following command assumes a UI project in client/
	# cd client && npm install && npm run tauri build

stop:
	@echo "Stopping development environment..."
	cd infra && docker-compose down
