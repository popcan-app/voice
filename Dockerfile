FROM --platform=$BUILDPLATFORM rust:1.95-slim-trixie@sha256:e14e87345b4d5964ddcc3491d27ee046a0f23820f340c3c1e24da6880141f7c0 AS tools
RUN apt-get update -qq && apt-get install -qq -y --no-install-recommends ca-certificates cmake curl g++ git make python3 \
  gcc-aarch64-linux-gnu g++-aarch64-linux-gnu libc6-dev-arm64-cross > /dev/null
WORKDIR /src

FROM tools AS espeak
COPY scripts/espeak.sh scripts/
COPY speak/espeak speak/espeak
RUN sh scripts/espeak.sh source /espeak-ng && sh scripts/espeak.sh data /espeak-ng /out/share/voice

FROM tools AS hear
ARG TARGETARCH
COPY Cargo.toml Cargo.lock ./
COPY scripts/hear.sh scripts/
COPY recognize recognize
COPY browser/Cargo.toml browser/
COPY browser/src browser/src
COPY start start
COPY models models
COPY vendor vendor
RUN sh scripts/hear.sh "$TARGETARCH" /out

FROM tools AS browser
COPY Cargo.toml Cargo.lock ./
COPY scripts/browser.sh scripts/browser.py scripts/rustc.sh scripts/
COPY recognize recognize
COPY start start
COPY models models
COPY vendor vendor
COPY browser browser
RUN sh scripts/browser.sh /out/share/voice/browser

FROM espeak AS speak
ARG TARGETARCH
RUN sh scripts/espeak.sh "$TARGETARCH" /espeak-ng /lib-espeak
COPY scripts/speak.sh scripts/
COPY speak speak
RUN sh scripts/speak.sh "$TARGETARCH" /lib-espeak /out && mkdir -p /out/share/voice/sounds && cp speak/sounds/* /out/share/voice/sounds/

FROM tools AS rest
ARG TARGETARCH
COPY scripts/runtime.sh scripts/
RUN sh scripts/runtime.sh "$TARGETARCH" /out
COPY LICENSE NOTICE THIRD-PARTY AUTHORS.md /out/licences/
COPY licences/models /out/licences/models
COPY speak/LICENSE speak/NOTICE speak/THIRD-PARTY /out/licences/speak/
COPY vendor/tinyasr/LICENSE /out/licences/tinyasr/LICENSE
COPY languages.json /out/share/voice/

FROM scratch AS files
COPY --from=hear /out /
COPY --from=browser /out /
COPY --from=speak /out /
COPY --from=rest /out /

FROM gcr.io/distroless/cc-debian13:nonroot@sha256:147226966a55b5d45e282d5c504872f2b0abcc2ef2a3a7eba44f8e175f872bdd
COPY --from=files / /opt/voice/
USER 65532:65532
WORKDIR /
STOPSIGNAL SIGKILL
ENTRYPOINT ["/opt/voice/bin/voice"]
CMD ["--run", "/run/voice", "--models", "/models"]
