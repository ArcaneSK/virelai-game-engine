use std::cell::RefCell;
use std::rc::Rc;
use virelai_core::events::*;

#[test]
fn emit_and_handle_event() {
    let mut bus = EventBus::new();
    let received = Rc::new(RefCell::new(Vec::new()));
    let received_clone = received.clone();

    bus.subscribe(EventPriority::Script, move |event: &EngineEvent| {
        if let EngineEvent::FlagChanged { key, .. } = event {
            received_clone.borrow_mut().push(key.clone());
        }
        EventResult::Continue
    });

    bus.emit(EngineEvent::FlagChanged {
        key: "test_flag".into(),
        value: true,
    });
    bus.dispatch();

    assert_eq!(*received.borrow(), vec!["test_flag".to_string()]);
}

#[test]
fn events_dispatched_in_priority_order() {
    let mut bus = EventBus::new();
    let order = Rc::new(RefCell::new(Vec::new()));

    let o1 = order.clone();
    bus.subscribe(EventPriority::Script, move |_: &EngineEvent| {
        o1.borrow_mut().push("script");
        EventResult::Continue
    });

    let o2 = order.clone();
    bus.subscribe(EventPriority::System, move |_: &EngineEvent| {
        o2.borrow_mut().push("system");
        EventResult::Continue
    });

    let o3 = order.clone();
    bus.subscribe(EventPriority::Plugin, move |_: &EngineEvent| {
        o3.borrow_mut().push("plugin");
        EventResult::Continue
    });

    bus.emit(EngineEvent::FlagChanged {
        key: "x".into(),
        value: true,
    });
    bus.dispatch();

    assert_eq!(*order.borrow(), vec!["system", "plugin", "script"]);
}

#[test]
fn consumed_event_stops_propagation() {
    let mut bus = EventBus::new();
    let reached_script = Rc::new(RefCell::new(false));

    bus.subscribe(EventPriority::System, |_: &EngineEvent| {
        EventResult::Consumed
    });

    let flag = reached_script.clone();
    bus.subscribe(EventPriority::Script, move |_: &EngineEvent| {
        *flag.borrow_mut() = true;
        EventResult::Continue
    });

    bus.emit(EngineEvent::FlagChanged {
        key: "x".into(),
        value: true,
    });
    bus.dispatch();

    assert!(!*reached_script.borrow());
}

#[test]
fn multiple_events_dispatch_in_order() {
    let mut bus = EventBus::new();
    let keys = Rc::new(RefCell::new(Vec::new()));
    let keys_clone = keys.clone();

    bus.subscribe(EventPriority::System, move |event: &EngineEvent| {
        if let EngineEvent::FlagChanged { key, .. } = event {
            keys_clone.borrow_mut().push(key.clone());
        }
        EventResult::Continue
    });

    bus.emit(EngineEvent::FlagChanged { key: "a".into(), value: true });
    bus.emit(EngineEvent::FlagChanged { key: "b".into(), value: true });
    bus.emit(EngineEvent::FlagChanged { key: "c".into(), value: true });
    bus.dispatch();

    assert_eq!(*keys.borrow(), vec!["a", "b", "c"]);
}

#[test]
fn same_priority_handlers_fire_in_registration_order() {
    let mut bus = EventBus::new();
    let order = Rc::new(RefCell::new(Vec::new()));

    let o1 = order.clone();
    bus.subscribe(EventPriority::Plugin, move |_: &EngineEvent| {
        o1.borrow_mut().push("first");
        EventResult::Continue
    });

    let o2 = order.clone();
    bus.subscribe(EventPriority::Plugin, move |_: &EngineEvent| {
        o2.borrow_mut().push("second");
        EventResult::Continue
    });

    bus.emit(EngineEvent::FlagChanged { key: "x".into(), value: true });
    bus.dispatch();

    assert_eq!(*order.borrow(), vec!["first", "second"]);
}

#[test]
fn dispatch_clears_queue() {
    let mut bus = EventBus::new();
    let count = Rc::new(RefCell::new(0u32));
    let count_clone = count.clone();

    bus.subscribe(EventPriority::System, move |_: &EngineEvent| {
        *count_clone.borrow_mut() += 1;
        EventResult::Continue
    });

    bus.emit(EngineEvent::FlagChanged { key: "x".into(), value: true });
    bus.dispatch();
    bus.dispatch(); // Second dispatch should do nothing

    assert_eq!(*count.borrow(), 1);
}
