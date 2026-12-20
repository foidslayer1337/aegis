use aegis::{
    core::{self, Desktop, Endpoint, Profile, Request, Status},
    epoch,
};
use rusqlite::{Connection, OpenFlags};
use std::{
    path::{Path, PathBuf},
    process::{Child, Command},
    thread,
    time::{Duration, Instant},
};

struct TestDir(PathBuf);

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

struct TestChild(Child);

impl Drop for TestChild {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

fn launch(role: &str, dir: &Path) -> Command {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .args(["--ignored", "--exact", "core_child", "--nocapture"])
        .env("AEGIS_TEST_CORE_ROLE", role)
        .env("AEGIS_TEST_CORE_DIR", dir);
    command
}

fn wait(child: &mut TestChild, seconds: u64) -> std::process::ExitStatus {
    let start = Instant::now();
    loop {
        if let Some(status) = child.0.try_wait().unwrap() {
            return status;
        }
        assert!(
            start.elapsed() < Duration::from_secs(seconds),
            "Test process timed out"
        );
        thread::sleep(Duration::from_millis(50));
    }
}

#[test]
#[ignore = "spawned by the lifecycle test"]
fn core_child() {
    let role = std::env::var("AEGIS_TEST_CORE_ROLE").unwrap();
    let dir = PathBuf::from(std::env::var_os("AEGIS_TEST_CORE_DIR").unwrap());
    if role == "sampler" {
        core::run(
            &dir,
            Profile {
                interval: 2,
                eco: false,
            },
        )
        .unwrap();
        return;
    }
    let desktop = Desktop::spawn(Ok(dir.clone())).unwrap();
    core::runtime().unwrap().block_on(async {
        let status: Status = desktop.request(Request::Status).await.unwrap();
        assert!(status.background);
        assert_eq!(status.cadence, Some(2));
        if role == "first-window" {
            desktop.request::<()>(Request::Configure(1)).await.unwrap();
        } else {
            let from = std::env::var("AEGIS_TEST_CORE_FROM")
                .unwrap()
                .parse()
                .unwrap();
            let archive: Vec<aegis::history::Point> = desktop
                .request(Request::History(from, epoch() + 1))
                .await
                .unwrap();
            assert!(!archive.is_empty());
            assert!(archive.iter().all(|row| row.at >= from));
            let report: Vec<aegis::reports::Bucket> = desktop
                .request(Request::Report(vec![aegis::reports::Slot {
                    start: from,
                    end: epoch() + 1,
                    offset: 0,
                }]))
                .await
                .unwrap();
            assert!(report[0].count > 0);
            assert!(!desktop.stop().await.unwrap().sampler.background);
        }
    });
}

#[test]
fn background_sampler_survives_client_exit_and_stops_cleanly() {
    let dir = TestDir(std::env::temp_dir().join(format!(
        "aegis-core-{}-{}",
        std::process::id(),
        epoch()
    )));
    std::fs::create_dir(&dir.0).unwrap();
    let path = dir.0.canonicalize().unwrap();
    let mut sampler = TestChild(launch("sampler", &path).spawn().unwrap());
    let runtime = core::runtime().unwrap();
    let endpoint = Endpoint::new(&path).unwrap();
    let started = Instant::now();
    loop {
        if matches!(
            runtime.block_on(core::call(&endpoint, &Request::Status)),
            Ok(Ok(_))
        ) {
            break;
        }
        assert!(
            sampler.0.try_wait().unwrap().is_none(),
            "Background sampler exited before attaching"
        );
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "Background sampler did not accept a client"
        );
        thread::sleep(Duration::from_millis(100));
    }
    assert!(
        core::Engine::open(&path).is_err(),
        "Two samplers acquired the same database"
    );
    let mut first = TestChild(launch("first-window", &path).spawn().unwrap());
    assert!(wait(&mut first, 20).success());
    let closed = epoch();

    // Observe the database read-only while neither desktop client is running.
    let reader = Connection::open_with_flags(
        path.join("metrics.sqlite3"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let interval_started = Instant::now();
    loop {
        let items: i64 = reader
            .query_row(
                "SELECT COUNT(*) FROM samples WHERE at>=?",
                [closed],
                |row| row.get(0),
            )
            .unwrap();
        if items > 0 {
            break;
        }
        assert!(
            sampler.0.try_wait().unwrap().is_none(),
            "Closing the client stopped the sampler"
        );
        assert!(
            interval_started.elapsed() < Duration::from_secs(73),
            "No history was saved between clients"
        );
        thread::sleep(Duration::from_millis(200));
    }
    drop(reader);
    let mut next = TestChild(
        launch("second-window", &path)
            .env("AEGIS_TEST_CORE_FROM", closed.to_string())
            .spawn()
            .unwrap(),
    );
    assert!(wait(&mut next, 20).success());
    assert!(wait(&mut sampler, 5).success());
    assert!(runtime
        .block_on(core::call(&endpoint, &Request::Status))
        .is_err());
    assert!(
        core::Engine::open(&path).is_ok(),
        "The sampler lock remained after shutdown"
    );
}
