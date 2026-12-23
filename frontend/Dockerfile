FROM debian:trixie-slim AS build

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl git unzip xz-utils

# define variables
ARG FLUTTER_SDK=/usr/local/flutter
ARG FLUTTER_VERSION=3.50.4

# setup flutter:
RUN git clone --depth 1 --branch $FLUTTER_VERSION https://github.com/flutter/flutter.git $FLUTTER_SDK

ENV PATH="$FLUTTER_SDK/bin:${PATH}"

RUN flutter precache --web

WORKDIR /app

# load dependencies
COPY pubspec.yaml pubspec.lock ./
RUN flutter pub get --enforce-lockfile

# caddy serves the app and the api on the same host, so a relative url is enough
COPY . .
RUN flutter build web --release --dart-define API_URL=/api

FROM caddy:2-alpine AS final

COPY Caddyfile /etc/caddy/Caddyfile
COPY --from=build /app/build/web /srv

EXPOSE 80
