# syntax=docker/dockerfile:1
FROM node:23 as frontend
WORKDIR /mahabits/frontend

COPY frontend/package*.json ./

RUN npm ci
COPY frontend/ .
RUN npm run build

FROM rust:slim-trixie as backend
WORKDIR /mahabits/backend

COPY backend/ .
COPY --from=frontend mahabits/frontend/dist/ /mahabits/frontend/dist

RUN cargo build --release



FROM debian:slim-trixie

RUN useradd -r mahabits && install -d -o mahabits /data
COPY --from=backend mahabits/backend/target/releaase/mahabits /usr/local/bin
USER mahabits

ENV MAHABITS_DB="/data/{$MAHABITS_DB}"
ENV MAHABITS_ADDR="{$MAHABITS_ADDR}"
EXPOSE 3000

CMD ["mahabits"]

