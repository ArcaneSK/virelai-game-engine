//! Integration tests for recent projects manager.

use virelai_project::recent_projects::RecentProjectsList;

#[test]
fn add_and_list_projects() {
    let mut list = RecentProjectsList::default();
    list.add("Alpha", "/projects/alpha/project.toml");
    list.add("Beta", "/projects/beta/project.toml");

    assert_eq!(list.list().len(), 2);
    // Newest first
    assert_eq!(list.list()[0].name, "Beta");
    assert_eq!(list.list()[1].name, "Alpha");
}

#[test]
fn remove_by_path() {
    let mut list = RecentProjectsList::default();
    list.add("Alpha", "/projects/alpha/project.toml");
    list.add("Beta", "/projects/beta/project.toml");
    list.add("Gamma", "/projects/gamma/project.toml");

    list.remove("/projects/beta/project.toml");

    assert_eq!(list.list().len(), 2);
    assert_eq!(list.list()[0].name, "Gamma");
    assert_eq!(list.list()[1].name, "Alpha");
}

#[test]
fn cap_at_20() {
    let mut list = RecentProjectsList::default();
    for i in 0..30 {
        list.add(&format!("Project {i}"), &format!("/p/{i}/project.toml"));
    }
    assert_eq!(list.list().len(), 20);
    // Most recent is Project 29
    assert_eq!(list.list()[0].name, "Project 29");
    // Oldest kept is Project 10 (30 - 20 = 10)
    assert_eq!(list.list()[19].name, "Project 10");
}

#[test]
fn round_trip_via_temp_dir() {
    let tmp = std::env::temp_dir().join("virelai_recent_integ_rt");
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();

    let file_path = tmp.join("recent_projects.toml");

    // Build a list and serialize
    let mut list = RecentProjectsList::default();
    list.add("Game One", "/one/project.toml");
    list.add("Game Two", "/two/project.toml");

    let content = toml::to_string_pretty(&list).expect("serialize");
    std::fs::write(&file_path, &content).unwrap();

    // Load back
    let loaded_content = std::fs::read_to_string(&file_path).unwrap();
    let loaded: RecentProjectsList = toml::from_str(&loaded_content).unwrap();

    assert_eq!(loaded.projects.len(), 2);
    assert_eq!(loaded.projects[0].name, "Game Two");
    assert_eq!(loaded.projects[1].name, "Game One");
    // Timestamps should be non-empty
    assert!(!loaded.projects[0].last_opened.is_empty());

    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn empty_file_returns_empty_list() {
    let loaded: RecentProjectsList = toml::from_str("").unwrap_or_default();
    assert!(loaded.projects.is_empty());
}

#[test]
fn duplicate_add_moves_to_top() {
    let mut list = RecentProjectsList::default();
    list.add("First", "/first/project.toml");
    list.add("Second", "/second/project.toml");
    list.add("Third", "/third/project.toml");

    // Re-add First -- should move to top
    list.add("First", "/first/project.toml");

    assert_eq!(list.list().len(), 3);
    assert_eq!(list.list()[0].name, "First");
    assert_eq!(list.list()[1].name, "Third");
    assert_eq!(list.list()[2].name, "Second");
}
