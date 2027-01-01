enum State {
    Ready,
    Requested,
}

struct Request {
    state: State,
}

fn allocate() {}

fn transition(request: &mut Request) {
    request.state = State::Requested;
    allocate();
}
