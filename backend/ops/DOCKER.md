# Backend Docker workflow

> Reviewer note: replace `<repo-root>` with your own local clone path.

## 1) Prepare SQLx offline metadata

`sqlx::query!` and `sqlx::query_as!` in this codebase require query metadata for offline builds.

Start Postgres (host port 5432) and run:

```bash
cd <repo-root>/backend
export DATABASE_URL=postgres://postgres:postgres@localhost:5432/tasks
./ops/prepare-sqlx-offline.sh
```

This updates `.sqlx/`. Commit that directory.

## 2) Build and run with Docker Compose

```bash
cd <repo-root>/backend
docker compose -f ops/compose.yml up --build
```

Services:
- Backend: `http://127.0.0.1:8080`
- Swagger UI: `http://127.0.0.1:8080/swagger-ui`
- OpenAPI JSON: `http://127.0.0.1:8080/swagger-ui/openapi.json`

## 3) Rebuild after SQL changes

Whenever SQL statements or migrations change:

1. Run `./ops/prepare-sqlx-offline.sh`
2. Commit updated `.sqlx/`
3. Rebuild image with `docker compose -f ops/compose.yml up --build`
