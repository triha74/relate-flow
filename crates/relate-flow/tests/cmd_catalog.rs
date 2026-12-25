//! Arguments before the plan name, the plan list in the top help, and text output.

#[path = "common/mod.rs"]
mod common;

use common::{add_plain, bin, goal, Store};

fn stdout(args: &[&str]) -> String {
    let out = bin().args(args).assert().success();
    String::from_utf8(out.get_output().stdout.clone()).unwrap()
}

#[test]
fn the_top_help_lists_every_kind_of_plan() {
    let store = Store::new();
    let path = store.path().to_string();
    let database = format!("--database={path}");
    let long_goal = "g".repeat(80);
    goal(&store, &long_goal);
    add_plain(&store, "parse");

    let drafted = stdout(&[&database]);
    assert!(drafted.contains("template draft"), "{drafted}");
    assert!(
        drafted.contains(&format!("{}…", "g".repeat(72))),
        "{drafted}"
    );

    store.run(&["commit"]);
    store.run(&["execute", "first"]);
    store.run(&["execute", "second"]);
    let committed = stdout(&[&database, "--help"]);
    assert!(committed.contains("template v1 "), "{committed}");
    assert!(committed.contains("execution of plan v1"), "{committed}");

    store.run(&["revise"]);
    stdout(&["second", "revise", "-d", &path]);
    let revised = stdout(&["--help", &database, "plan"]);
    assert!(revised.contains("template v1, draft"), "{revised}");
    assert!(revised.contains("execution v1, draft"), "{revised}");
    assert!(revised.contains("execution of plan v1"), "{revised}");
}

#[test]
fn a_double_dash_ends_the_leading_options_and_a_plan_takes_help() {
    let store = Store::new();
    goal(&store, "g");
    let shown = stdout(&["--", "plan", "show", "-d", store.path()]);
    assert!(shown.contains("\"plan\":\"plan\""), "{shown}");
    let help = stdout(&["plan", "--help"]);
    assert!(help.contains("Usage: relate-flow"), "{help}");
}

#[test]
fn text_output_draws_inputs_and_keeps_errors_as_json() {
    let store = Store::new();
    let missing = store.fail(&["show", "--output", "text"], 4);
    assert_eq!(missing["error"]["code"], "no_plan");
    goal(&store, "g");
    add_plain(&store, "parse");
    store.run(&["commit"]);
    let template = store.fail(&["next", "--agent", "worker", "--output", "text"], 4);
    assert_eq!(template["error"]["code"], "not_a_run");
    let empty = store.fail(&["execute", "run", "--input", "case="], 2);
    assert_eq!(empty["error"]["code"], "usage");

    store.execute();
    let out = store.cmd(&["show", "--output", "text"]).assert().success();
    let text = String::from_utf8(out.get_output().stdout.clone()).unwrap();
    assert!(text.starts_with("run\ng\ncase: the case\n"), "{text}");
}
