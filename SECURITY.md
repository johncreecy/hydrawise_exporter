# Security policy

This is a personal project that I work on occasionally. I will look at security
reports when I can, but I can't promise a response or fix time.

## Supported versions

Only the latest code on `main` is supported.

## Reporting a vulnerability

Please do not open a public issue for a security problem.

Report it privately with GitHub's
[private vulnerability reporting](../../security/advisories/new)
(the **Security** tab, then **Report a vulnerability**).

## Scope notes

- The exporter has no authentication or TLS of its own. Keep its port on a trusted
  network, or put it behind a reverse proxy or firewall.
- Never include your Hydrawise API key in a report. The API takes the key in the
  URL, so check any URLs you paste. Redact controller and customer IDs too.
