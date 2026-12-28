# Wraps the static binaries from scripts/build.sh, so run that first.
FROM gcr.io/distroless/static:nonroot@sha256:8ce6dd87e9823c5b48dcfb2c8604714ccb351ce59607327bcc4957448da279b5
ARG TARGETARCH
COPY out/hydrawise_exporter-linux-${TARGETARCH} /hydrawise_exporter
ENV METRICS_LISTENER_ADDR=0.0.0.0:9899
EXPOSE 9899
# As PID 1 it would ignore SIGTERM and stop only after a timeout; it has no state to save.
STOPSIGNAL SIGKILL
ENTRYPOINT ["/hydrawise_exporter"]
