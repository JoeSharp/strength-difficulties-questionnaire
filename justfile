set dotenv-load

APPLICATION_NAME := env_var("APPLICATION_NAME")
DB_MODULE := env_var("DB_MODULE")
SUBMISSION_API_MODULE := env_var("SUBMISSION_API_MODULE")
ANALYSIS_API_MODULE := env_var("ANALYSIS_API_MODULE")
ANALYSIS_REST_API_IMAGE := env_var("ANALYSIS_REST_API_IMAGE")
ANALYSIS_MCP_SERVER_IMAGE := env_var("ANALYSIS_MCP_SERVER_IMAGE")
ANALYSIS_UI_MODULE := env_var("ANALYSIS_UI_MODULE")
SUBMISSION_UI_MODULE := env_var("SUBMISSION_UI_MODULE")
SDQ_DATABASE_NAME := env_var("SDQ_DATABASE_NAME")
SDQ_DATABASE_USERNAME := env_var("SDQ_DATABASE_USERNAME")
SDQ_DATABASE_PASSWORD := env_var("SDQ_DATABASE_PASSWORD")
SDQ_TEST_DATABASE_USERNAME := env_var("SDQ_TEST_DATABASE_USERNAME")
SDQ_TEST_DATABASE_PASSWORD := env_var("SDQ_TEST_DATABASE_PASSWORD")

# Default task
default: docker-run-app

# Run the whole application locally in Docker
run: docker-run-app
start: docker-run-app

# Stop the application
stop: docker-stop-all

# Install Analysis UI dependencies
install-analysis-ui:
    npm install --prefix {{ ANALYSIS_UI_MODULE }}

# Build the Analysis user interface
build-analysis-ui: install-analysis-ui
    npm run build --prefix {{ ANALYSIS_UI_MODULE }}

# Install Submission UI dependencies
install-submission-ui:
    npm install --prefix {{ SUBMISSION_UI_MODULE }}

# Build the Submission user interface
build-submission-ui: install-submission-ui
    npm run build --prefix {{ SUBMISSION_UI_MODULE }}

run-analysis-api:
    ANALYSIS_UI_RESOURCES_DIR="{{ ANALYSIS_UI_MODULE }}/dist" \
    cargo run --manifest-path sdq-analysis-api/app/Cargo.toml

run-dev-analysis-api: build-analysis-ui run-analysis-api

run-submission-api:
    cd {{ SUBMISSION_API_MODULE }} && \
        DATABASE_URL="postgres://{{ SDQ_DATABASE_USERNAME }}:{{ SDQ_DATABASE_PASSWORD }}@localhost:5432/{{ SDQ_DATABASE_NAME }}?sslmode=disable" \
        SUBMISSION_UI_RESOURCES_DIR="../{{ SUBMISSION_UI_MODULE }}/dist" \
         go run ./app

run-submission-api-build-ui: build-submission-ui run-submission-api

build-analysis-api:
    cargo build --manifest-path {{ ANALYSIS_API_MODULE }}/app/rest-api/Cargo.toml

dependencies-analysis-api:
    cargo outdated --workspace --manifest-path {{ ANALYSIS_API_MODULE }}/Cargo.toml

build-submission-api:
    cd {{ SUBMISSION_API_MODULE }} && go build -o dist/sdq-submission-api-go ./app/rest-api

# Runs the analysis UI in hot reloading mode.
run-analysis-ui-dev:
    npm run dev --prefix {{ ANALYSIS_UI_MODULE }}

run-analysis-ui: install-analysis-ui run-analysis-ui-dev

# Runs the submission UI in hot reloading mode
run-submission-ui: install-submission-ui
    npm run dev --prefix {{ SUBMISSION_UI_MODULE }}

# Run the backend unit tests
test-analysis-api:
    cargo test --manifest-path sdq-analysis-api/app/rest-api/Cargo.toml

# Run the dependencies required by unit tests
# Always clean them out first
docker-run-test-deps:
    docker compose -f local/docker-compose.test.yaml down --volumes
    docker compose -f local/docker-compose.test.yaml up --build --wait -d

# Run the unit tests, which depends on us running containers
run-tests: docker-run-test-deps
    cargo test --manifest-path sdq-analysis-api/app/rest-api/Cargo.toml

# Run the app images as they are
docker-run-app-no-build:
    docker compose -f local/docker-compose.yaml --profile analysis up -d --wait

# Run the entire system up within Docker
docker-run-app:
    docker compose -f local/docker-compose.yaml --profile analysis-app --profile submission-app up --build -d --wait

docker-run-go:
    docker compose -f local/docker-compose.yaml --profile submission-app up --build --wait

# Run the app dependencies in docker, but not the app itself
docker-run-deps:
    docker compose -f local/docker-compose.yaml up --build -d --wait

# Stop the application stack
docker-stop:
    docker compose -f local/docker-compose.yaml --profile analysis-app --profile submission-app down

# Stop the test dependencies
docker-stop-test:
    docker compose -f local/docker-compose.test.yaml --profile analysis-app --profile submission-app down

# Stop any docker containers relating to this application
docker-stop-all: docker-stop docker-stop-test

docker-build-analysis-app:
    docker build --target rest-api -t {{ ANALYSIS_REST_API_IMAGE }} -f Dockerfile.analysis .
    docker build --target mcp-server -t {{ ANALYSIS_MCP_SERVER_IMAGE }} -f Dockerfile.analysis .

docker-build-submission-app:
    docker build -t {{ SUBMISSION_API_MODULE }} -f Dockerfile.submission .

# Build the Docker image for the database migration
docker-build-db-migration:
    docker build -t {{ DB_MODULE }} {{ DB_MODULE }}/.

build: build-analysis-ui build-submission-ui build-analysis-api build-submission-api docker-build-db-migration docker-build-analysis-app docker-build-submission-app

# Run the migration on its own
database-migrate:
    docker compose -f local/docker-compose.yaml up --wait --build

# take down the docker stack, but also remove volumes
docker-clean:
    docker compose -f local/docker-compose.yaml down --volumes
    docker compose -f local/docker-compose.test.yaml down --volumes

# Connect a shell to the database.
database-connect:
    echo "Connecting to database"
    docker exec -it {{ APPLICATION_NAME }}-db psql -d {{ SDQ_DATABASE_NAME }} -U {{ SDQ_DATABASE_USERNAME }}

test-database-connect:
    echo "Connecting to test database"
    docker exec -it {{ APPLICATION_NAME }}-test-db psql -d {{ SDQ_DATABASE_NAME }} -U {{ SDQ_TEST_DATABASE_USERNAME }}
