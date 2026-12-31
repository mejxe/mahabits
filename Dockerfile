# syntax=docker/dockerfile:1
FROM node:26-slim AS frontend
WORKDIR /mahabits/frontend

COPY frontend/package*.json ./

RUN npm ci
COPY frontend/ .
RUN npm run build

FROM rust:slim-trixie AS backend
WORKDIR /mahabits/backend

COPY backend/ .
COPY --from=frontend /mahabits/frontend/dist/ /mahabits/frontend/dist

RUN cargo build --release



FROM debian:trixie

RUN useradd -r mahabits && install -d -o mahabits /data
COPY --from=backend /mahabits/backend/target/release/mahabits /usr/local/bin
USER mahabits

ENV MAHABITS_DB=/data/data.db
EXPOSE 3000

CMD ["mahabits"]

