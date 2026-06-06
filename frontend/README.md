# Frontend (Node.js)

Simple production-like frontend for the todo backend.

> Reviewer note: replace `<repo-root>` with your own local clone path.

## Requirements

- Node.js 20+
- Running backend API (default `http://127.0.0.1:8080`)

## Setup

```bash
cd <repo-root>/frontend
npm install
cp .env.example .env
```

## Run

```bash
npm run dev
```

Open:

- `http://127.0.0.1:3000`

## Run Full Stack With Docker

From project root:

```bash
cd <repo-root>
docker compose up --build
```

Then open:

- `http://127.0.0.1:3000` (frontend)
- `http://127.0.0.1:8080/swagger-ui` (backend docs)

## Environment

- `PORT`: frontend server port
- `API_BASE_URL`: backend base URL used by frontend proxy routes

Example:

```env
PORT=3000
API_BASE_URL=http://127.0.0.1:8080
```
