enum State {
    Stale,
}

struct Request {
    state: State,
}

fn allocate() {}

fn competing(request: &mut Request) {
    request.state = State::Stale;
    allocate();
    let effect = allocate;
    effect();
}
