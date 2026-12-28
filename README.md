# hydrawise_exporter

Prometheus exporter for Hydrawise irrigation controllers. It reports which zones
are running, using the Hydrawise cloud API (v1).

This is a personal project that I work on occasionally. Updates, fixes and replies
may be slow or may not happen.

```sh
export HYDRAWISE_API_KEY=your_key
export HYDRAWISE_CONTROLLER_ID=123456
export METRICS_LISTENER_ADDR=0.0.0.0:9899
cargo run --release
curl localhost:9899/metrics
```

| Environment | Meaning |
| --- | --- |
| `HYDRAWISE_API_KEY` | API key, from **Account Details** in Hydrawise |
| `HYDRAWISE_CONTROLLER_ID` | Controller to read |
| `METRICS_LISTENER_ADDR` | Address and port to listen on |

All three are required. To find your controller ID:

```sh
curl "https://api.hydrawise.com/api/v1/customerdetails.php?api_key=$HYDRAWISE_API_KEY"
```

The endpoint has no authentication, so keep it on a trusted network, or listen on
`127.0.0.1:9899` if Prometheus runs on the same machine.

## Install

Prebuilt Linux binaries (amd64, arm64) are on the
[Releases page](https://github.com/johncreecy/hydrawise_exporter/releases), with a
`SHA256SUMS` file to check them against.

Both options below read the settings from a `config.env` file. It holds your API
key, so keep it private (`chmod 600 config.env`):

```sh
HYDRAWISE_API_KEY=your_key
HYDRAWISE_CONTROLLER_ID=123456
METRICS_LISTENER_ADDR=0.0.0.0:9899
```

### Docker

The image is on GitHub Container Registry:

```sh
docker run -d --name hydrawise_exporter --restart unless-stopped \
  -p 127.0.0.1:9899:9899 --env-file config.env \
  ghcr.io/johncreecy/hydrawise_exporter:latest
```

`127.0.0.1:` publishes the port on this machine only. If Prometheus runs on
another host, publish on that machine's LAN address instead.

### systemd

Copy the binary, `hydrawise-exporter.service` and `config.env` to the host, then:

```sh
sudo install -m 755 hydrawise_exporter-linux-amd64 /usr/local/bin/hydrawise_exporter
sudo install -m 644 hydrawise-exporter.service /etc/systemd/system/
sudo install -D -m 600 config.env /etc/hydrawise-exporter/config.env
sudo systemctl daemon-reload
sudo systemctl enable --now hydrawise-exporter
```

When upgrading, finish with `sudo systemctl restart hydrawise-exporter`.

## Prometheus

```yaml
scrape_configs:
  - job_name: hydrawise
    scrape_interval: 15s
    static_configs:
      - targets: ["localhost:9899"]
```

The Hydrawise API is rate limited, so it is called at most once a minute, and
scrapes in between get the cached result. After a failure it waits 5 minutes
before trying again.

## Grafana dashboard

Import [`grafana/hydrawise-irrigation.json`](grafana/hydrawise-irrigation.json)
with **Dashboards → New → Import**, then pick your Prometheus datasource. The
Hydrawise API tile expects the scrape job to be named `hydrawise`, as above.

## Metrics

| Metric | Meaning |
| --- | --- |
| `hydrawise_zone_running` | 1 if the zone is watering, with a `zone` label |
| `hydrawise_up` | 0 if the last call to Hydrawise failed |

If a call fails, `/metrics` still answers with `hydrawise_up 0` and no zone
values.

Approximate seconds watered per zone in the last day:

```promql
avg_over_time(hydrawise_zone_running[1d]) * 86400
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for sending a change, and
[SECURITY.md](SECURITY.md) for reporting a security problem.

## License

[Apache License 2.0](LICENSE). This project is not affiliated with Hydrawise or Hunter Industries.
