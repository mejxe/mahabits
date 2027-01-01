# mahabits

A self-hosted habit tracker with a REST API and a small web interface.

You create a goal, pick what you want to count (pages, kilometers, commits) and post a number for each day. mahabits stores the history, calculates the total and the current streak, and draws it all on a page you can share.

I wrote it mainly to learn Rust and backend development, so I tried to keep the code simple and the number of dependencies low. The frontend was built with the help of LLMs.

![Goal page with the current streak and a chart of the last 6 months](docs/goal-page.png)

## Features

- Goals with a custom unit and an optional daily, weekly or monthly frequency.
- Streaks for goals that have a frequency. Entries for these goals are only accepted for the current day, week or month (UTC).
- Actions that link goals together. For example, an entry in `reading` can also be added to `learning`.
- Public profiles and goal pages with charts of the last 6 months, the last 15 days and the current year.
- API key authentication for everything that changes a user's data. The database only stores SHA-256 hashes of the keys.
- API reference served by the app itself at `/docs`.

The web interface is read-only for now. Accounts, goals and entries are created through the API.

## Tech stack

| Part     | Technologies                                    |
| -------- | ----------------------------------------------- |
| Backend  | Rust, axum, tokio, sqlx          |
| Database | SQLite                                          |
| Frontend | React 19, TypeScript, React Router, Vite        |
| API docs | OpenAPI, Scalar                                 |
| Tests    | `cargo test`, Vitest, React Testing Library     |

In a release build the frontend is embedded in the backend binary with `rust-embed`, so the whole app is one executable and one SQLite file.

## Running with Docker

docker compose:

```sh
git clone https://github.com/mejxe/mahabits.git
cd mahabits
docker compose up -d --build
```

The app will be available at <http://localhost:3000>, and the API reference at <http://localhost:3000/docs>.

The database is kept in the `mahabits-data` volume, so it survives.

### Building the image manually

```sh
docker build -t mahabits .
docker run -d --init --name mahabits -p 3000:3000 -v mahabits-data:/data mahabits
```

The Dockerfile has three stages:

1. `node:26-slim` installs the npm packages and builds the frontend.
2. `rust:slim-trixie` compiles the backend in release mode with the built frontend embedded in it.
3. `debian:trixie` gets only the final binary and runs it as an unprivileged user.

The app speaks plain HTTP, use proxy for HTTPS.

## Configuration

| Variable        | Default                                                              | Description                     |
| --------------- | -------------------------------------------------------------------- | ------------------------------- |
| `MAHABITS_ADDR` | `0.0.0.0:3000`                                                       | Address the server listens on   |
| `MAHABITS_DB`   | `data.db` (release), `dev.db` (debug), `/data/data.db` (Docker image) | Path to the SQLite file         |

The database file is created on the first start, and migrations run automatically.

## API

Successful responses are wrapped in `{"response": ...}`. Reading is public, and requests that change a user's data need the `api-key` header. You get the key when you create an account:

```sh
curl http://localhost:3000/api/users \
  -H 'Content-Type: application/json' \
  -d '{"username": "alice", "displayName": "Alice"}'
```

The key is shown only once, so save it.

The other endpoints are described in the API reference at `/docs` on a running instance, generated from [`backend/api.yaml`](backend/api.yaml).

## Project structure

```
backend/
  api.yaml       OpenAPI specification
  migrations/    database schema
  seeds/         test data for debug builds
  src/           API server
frontend/
  src/           React app
Dockerfile
compose.yaml
```
## License

[MIT](LICENSE)
