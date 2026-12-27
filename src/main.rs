use prometheus::{IntGauge, IntGaugeVec, Opts, Registry, TextEncoder};
use serde::Deserialize;
use std::{
    error::Error,
    time::{Duration, Instant},
};

const STATUS_SCHEDULE_URL: &str = "https://api.hydrawise.com/api/v1/statusschedule.php";
const POLL_INTERVAL_SEC: u64 = 60;
const FAILURE_RETRY_INTERVAL_SEC: u64 = 300;
const HYDRAWISE_API_TIMEOUT: Duration = Duration::from_secs(8);

#[derive(Deserialize)]
struct StatusSchedule {
    nextpoll: u64,
    relays: Vec<Relay>,
}

#[derive(Deserialize)]
struct Relay {
    name: String,
    time: u64,
}

fn fetch(key: &str, controller_id: &str) -> Result<StatusSchedule, Box<dyn Error + Send + Sync>> {
    Ok(ureq::get(STATUS_SCHEDULE_URL)
        .query("api_key", key)
        .query("controller_id", controller_id)
        .config()
        .timeout_global(Some(HYDRAWISE_API_TIMEOUT))
        .build()
        .call()?
        .body_mut()
        .read_json()?)
}

fn render(schedule: &StatusSchedule) -> Result<String, prometheus::Error> {
    let registry = Registry::new();

    let up = IntGauge::new("hydrawise_up", "Whether the last poll succeeded")?;
    registry.register(Box::new(up.clone()))?;
    up.set(1);

    let running = IntGaugeVec::new(
        Opts::new("hydrawise_zone_running", "Whether the zone is watering"),
        &["zone"],
    )?;
    registry.register(Box::new(running.clone()))?;

    for zone in &schedule.relays {
        running
            .with_label_values(&[zone.name.trim()])
            .set(i64::from(zone.time == 1));
    }

    TextEncoder::new().encode_to_string(&registry.gather())
}

fn fetch_metrics(
    key: &str,
    controller_id: &str,
) -> Result<(String, u64), Box<dyn Error + Send + Sync>> {
    let schedule = fetch(key, controller_id)?;
    let text = render(&schedule)?;
    let wait = schedule.nextpoll.max(POLL_INTERVAL_SEC);
    Ok((text, wait))
}

fn poll(key: &str, controller_id: &str) -> (String, u64) {
    match fetch_metrics(key, controller_id) {
        Ok(result) => result,
        Err(e) => {
            eprintln!("poll failed: {e}");
            ("hydrawise_up 0\n".into(), FAILURE_RETRY_INTERVAL_SEC)
        }
    }
}

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    fn env(name: &str) -> Result<String, String> {
        std::env::var(name).map_err(|e| format!("{name}: {e}"))
    }

    let key = env("HYDRAWISE_API_KEY")?;
    let controller_id = env("HYDRAWISE_CONTROLLER_ID")?;
    let metrics_listener_addr = env("METRICS_LISTENER_ADDR")?;

    let mut body = String::new();
    let mut next_poll = Instant::now();

    let server = tiny_http::Server::http(metrics_listener_addr)?;
    for request in server.incoming_requests() {
        if Instant::now() >= next_poll {
            let wait;
            (body, wait) = poll(&key, &controller_id);
            next_poll = Instant::now() + Duration::from_secs(wait);
        }
        let _ = request.respond(tiny_http::Response::from_string(body.clone()));
    }
    Ok(())
}
