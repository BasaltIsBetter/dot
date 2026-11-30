use super::*;
use crate::fleet::tests::Fake;

const ANSWERS: &str = r#"cat > "$HERE/prompt"
echo '{"type":"assistant","message":{"content":[{"type":"text","text":"I look."}]}}'
echo '{"type":"result","is_error":false,"result":"Done."}'"#;
const HANGS: &str = "sleep 30";
const ENDED: &str = r#"printf '%s\n' "$*" > "$HERE/ended""#;

fn called(fake: &Fake, cancellation: &Cancellation) -> Result<Answer, CallError> {
    let call = Call {
        prompt: "Review this.",
        goes_on: false,
    };
    fake.fleet.call(
        (&fake.name, &fake.spec),
        &fake.project,
        &call,
        cancellation,
        &mut |_| {},
    )
}

#[test]
fn hands_the_prompt_and_returns_the_answer() {
    let fake = Fake::new("call-answer", ANSWERS);

    let answer = called(&fake, &Cancellation::new()).unwrap();

    assert_eq!(answer.text, "Done.");
    assert_eq!(fake.scratch.read("prompt"), "Review this.");
}

#[test]
fn tells_why_an_agent_failed() {
    let fake = Fake::new("call-failed", "echo 'claude: not found' >&2; exit 127");

    let failed = called(&fake, &Cancellation::new()).unwrap_err();

    assert!(failed.to_string().contains("claude: not found"));
}

#[test]
fn an_answer_from_a_program_that_fails_is_no_answer() {
    let mut fake = Fake::new("call-program", "echo half; exit 3");
    fake.spec.command = vec!["count".to_owned()];

    assert!(matches!(
        called(&fake, &Cancellation::new()),
        Err(CallError::Failed(_))
    ));
}

#[test]
fn a_call_that_ends_ends_what_it_left_running() {
    let fake = Fake::new("call-left", ANSWERS);
    fake.on_end(ENDED);

    called(&fake, &Cancellation::new()).unwrap();

    let log = fake.scratch.read("log");
    let mark = log.split_once("DOT_CALL=").unwrap().1;
    let mark = &mark[..32];
    assert!(
        fake.scratch
            .read("ended")
            .ends_with(&format!("dot-end-call {mark} finished\n"))
    );
}

#[test]
fn a_call_whose_container_fell_asleep_as_it_began_is_made_again() {
    let asleep_once = r#"if [ -f "$HERE/asleep" ]; then
  cat > /dev/null
  echo '{"type":"result","is_error":false,"result":"Done."}'
else
  : > "$HERE/asleep"
  echo exited > "$HERE/state"
  echo 'Error: container is not running' >&2
  exit 1
fi"#;
    let fake = Fake::new("call-asleep", asleep_once);

    let answer = called(&fake, &Cancellation::new()).unwrap();

    assert_eq!(answer.text, "Done.");
    assert_eq!(fake.runs_of("exec --interactive"), 2);
    assert_eq!(fake.runs_of("start"), 2);
}

#[test]
fn a_call_that_fails_in_a_container_still_awake_is_not_made_again() {
    let fake = Fake::new("call-awake", "echo 'claude: not found' >&2; exit 127");

    assert!(called(&fake, &Cancellation::new()).is_err());
    assert_eq!(fake.runs_of("exec --interactive"), 1);
}

#[test]
fn an_agent_that_said_something_is_never_called_twice() {
    let said = r#"echo '{"type":"assistant","message":{"content":[{"type":"text","text":"I look."}]}}'
echo exited > "$HERE/state"
exit 1"#;
    let fake = Fake::new("call-said", said);

    assert!(called(&fake, &Cancellation::new()).is_err());
    assert_eq!(fake.runs_of("exec --interactive"), 1);
}

#[test]
fn only_a_failure_before_any_word_may_be_made_again() {
    let unanswered = |error, silent| Unanswered { error, silent };

    assert!(unanswered(CallError::Failed(String::new()), true).may_be_made_again());
    assert!(unanswered(CallError::Engine(EngineError::Cancelled), true).may_be_made_again());
    assert!(!unanswered(CallError::Failed(String::new()), false).may_be_made_again());
    assert!(!unanswered(CallError::Stopped, true).may_be_made_again());
    assert!(!unanswered(CallError::TooLong(Duration::ZERO), true).may_be_made_again());
}

#[test]
fn stopping_a_call_ends_it_inside_the_container_too() {
    let fake = Fake::new("call-stopped", HANGS);
    fake.on_end(ENDED);
    let cancellation = Cancellation::new();
    let started = Instant::now();

    let stopped = thread::scope(|scope| {
        let handle = scope.spawn(|| called(&fake, &cancellation));
        while fake.runs_of("exec") == 0 && started.elapsed() < Duration::from_secs(10) {
            thread::sleep(Duration::from_millis(5));
        }
        cancellation.cancel();
        handle.join().unwrap()
    });

    assert!(matches!(stopped, Err(CallError::Stopped)));
    assert!(fake.scratch.path().join("ended").exists());
    assert!(started.elapsed() < Duration::from_secs(15));
    let log = fake.scratch.read("log");
    let mark = log.split_once("DOT_CALL=").unwrap().1;
    let mark = &mark[..32];
    assert!(log.contains(&format!("dot-end-call {mark} abandoned")));
    assert_eq!(fake.runs_of("stop"), 0);
}

#[test]
fn a_program_that_goes_on_after_its_answer_can_still_be_stopped() {
    let silent = r#"exec >&-; : > "$HERE/silent"; sleep 30"#;
    let fake = Fake::new("call-silent", silent);
    fake.on_end(ENDED);
    let cancellation = Cancellation::new();
    let started = Instant::now();

    let stopped = thread::scope(|scope| {
        let handle = scope.spawn(|| called(&fake, &cancellation));
        let silent = fake.scratch.path().join("silent");
        while !silent.exists() && started.elapsed() < Duration::from_secs(10) {
            thread::sleep(Duration::from_millis(5));
        }
        thread::sleep(LOOK * 2);
        cancellation.cancel();
        handle.join().unwrap()
    });

    assert!(matches!(stopped, Err(CallError::Stopped)));
    assert!(fake.scratch.path().join("ended").exists());
    assert!(started.elapsed() < Duration::from_secs(15));
}

#[test]
fn a_call_that_cannot_be_ended_alone_stops_with_its_container() {
    let fake = Fake::new("call-no-tools", HANGS);
    fake.on_end("exit 3");
    let cancellation = Cancellation::new();
    let started = Instant::now();

    let stopped = thread::scope(|scope| {
        let handle = scope.spawn(|| called(&fake, &cancellation));
        while fake.runs_of("exec") == 0 && started.elapsed() < Duration::from_secs(10) {
            thread::sleep(Duration::from_millis(5));
        }
        cancellation.cancel();
        handle.join().unwrap()
    });

    assert!(matches!(stopped, Err(CallError::Stopped)));
    assert_eq!(fake.runs_of("stop"), 1);
}

#[test]
fn an_agent_has_so_much_time_to_answer() {
    let (_held, lines) = sync_channel(1);

    let followed = follow(
        Some(&lines),
        Instant::now() + Duration::from_millis(60),
        &Cancellation::new(),
        &mut |_| {},
    );

    assert!(matches!(followed, Followed::UntilTooLate));
}

#[test]
fn a_call_takes_as_many_minutes_as_the_agent_is_given() {
    let spec = AgentSpec {
        minutes: 30,
        ..AgentSpec::default()
    };

    assert_eq!(time_limit(&spec), Duration::from_mins(30));
}

#[test]
fn two_calls_never_carry_the_same_mark() {
    assert_ne!(mark(), mark());
    assert_eq!(mark().len(), 32);
}
