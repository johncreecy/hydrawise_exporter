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
