# Todo App (Rust Backend + Node.js Frontend)

Production-style full-stack todo app:
- Backend: Rust (`axum`, `sqlx`, Postgres)
- Frontend: Node.js (`express`) serving a browser UI
- Infra: Docker Compose (frontend + backend + postgres)

> Reviewer note: replace `<repo-root>` with your own local clone path.

## Project Structure

- `<repo-root>/backend` Rust API service
- `<repo-root>/frontend` Node.js UI service
- `<repo-root>/compose.yml` full stack orchestration

## Prerequisites

Required:
- Docker Desktop (or Docker Engine) with Compose plugin

Optional (for local non-Docker development):
- Rust toolchain (`cargo`)
- Node.js 20+
- `sqlx-cli` (for refreshing `.sqlx` metadata)

## Quick Start (Recommended)

Run the entire app with one command:

```bash
cd <repo-root>
docker compose up --build
```

Open:
- Frontend UI: `http://127.0.0.1:3000`
- Backend Swagger UI: `http://127.0.0.1:8080/swagger-ui`
- Backend OpenAPI JSON: `http://127.0.0.1:8080/swagger-ui/openapi.json`

Stop:

```bash
docker compose down
```

Stop and remove DB volume:

```bash
docker compose down -v
```

## Services

From `<repo-root>/compose.yml`:
- `postgres` (port `5432`)
- `backend` (port `8080`)
- `frontend` (port `3000`)

The frontend proxies API requests to backend internally via Docker network (`http://backend:8080`).

## Backend Endpoints

Base URL: `http://127.0.0.1:8080`

- `GET /health`
- `GET /tasks`
- `POST /tasks`
- `GET /tasks/{id}`
- `PATCH /tasks/{id}`
- `DELETE /tasks/{id}`
- `GET /swagger-ui`
- `GET /swagger-ui/openapi.json`

## Frontend Endpoints

Base URL: `http://127.0.0.1:3000`

- `GET /` (Task Desk UI)
- `GET /healthz` (frontend health)
- `GET /api/tasks`
- `POST /api/tasks`
- `GET /api/tasks/:id`
- `PATCH /api/tasks/:id`
- `DELETE /api/tasks/:id`

`/api/*` routes are proxy routes to backend `/tasks*`.

## How to Test the Frontend

1. Start stack:

```bash
cd <repo-root>
docker compose up --build
```

2. Open `http://127.0.0.1:3000`

3. Verify core flows in UI:
- Create a task
- Change status (`todo` -> `in_progress` -> `done`)
- Delete a task
- Confirm list updates after each action

4. Verify health from terminal:

```bash
curl -sS http://127.0.0.1:3000/healthz
curl -sS http://127.0.0.1:8080/health
```

5. Verify proxy path:

```bash
curl -sS http://127.0.0.1:3000/api/tasks
```

## Troubleshooting

- Check running services:
```bash
docker compose ps
```

- View logs:
```bash
docker compose logs -f frontend
docker compose logs -f backend
docker compose logs -f postgres
```

- If backend image build fails due to SQLx metadata:
1. Ensure backend `.sqlx/` exists and is up to date.
2. Refresh metadata:
```bash
cd <repo-root>/backend
export DATABASE_URL=postgres://postgres:postgres@localhost:5432/tasks
./ops/prepare-sqlx-offline.sh
```
3. Rebuild:
```bash
cd <repo-root>
docker compose up --build
```
