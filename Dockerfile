FROM --platform=$BUILDPLATFORM rust:1.95-alpine@sha256:606fd313a0f49743ee2a7bd49a0914bab7deedb12791f3a846a34a4711db7ed2 AS build
ARG TARGETARCH
WORKDIR /src
COPY . .
RUN sh scripts/static.sh "$TARGETARCH" /out && mkdir -p /out/run

FROM scratch
COPY --from=build /out/voice-recognize /voice-recognize
COPY --from=build --chown=65532:65532 /out/run /run/voice
COPY LICENSE AUTHORS.md THIRD-PARTY /licences/
COPY vendor/tinyasr/LICENSE /licences/tinyasr/LICENSE
USER 65532:65532
STOPSIGNAL SIGKILL
ENTRYPOINT ["/voice-recognize"]
CMD ["serve", "--socket", "/run/voice/recognize.sock", "--models", "/models"]
