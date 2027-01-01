struct Expected {
    state: bool,
}

struct Other {
    state: bool,
}

impl Expected {
    fn update(&mut self) {
        self.state = true;
    }
}

impl Other {
    fn update(&mut self) {
        self.state = true;
    }
}
