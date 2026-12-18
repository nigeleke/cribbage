use tellus::{
    EventSourced, Hosted, Incoming, ReplyTo, StashMode, Stashed, Timed, TimerMode, Unstashed,
    Untimed,
    testing::{self, TestContext},
};

pub trait TestContextFactory<M, S>: TimerMode
where
    S: StashMode,
{
    fn create() -> TestContext<M, Self, S>
    where
        M: Send + 'static;
}

impl<M: Send + 'static> TestContextFactory<M, Unstashed> for Untimed {
    fn create() -> TestContext<M, Untimed, Unstashed> {
        TestContext::new()
    }
}

impl<M: Send + 'static> TestContextFactory<M, Stashed> for Untimed {
    fn create() -> TestContext<M, Untimed, Stashed> {
        TestContext::stashed()
    }
}

impl<M: Send + 'static> TestContextFactory<M, Unstashed> for Timed {
    fn create() -> TestContext<M, Timed, Unstashed> {
        TestContext::timed()
    }
}

impl<M: Send + 'static> TestContextFactory<M, Stashed> for Timed {
    fn create() -> TestContext<M, Timed, Stashed> {
        TestContext::timed_stashed()
    }
}

pub struct EntityFixture<E, R>
where
    E: EventSourced,
    E::Command: Send + 'static,
    E::Timers: Send + 'static + TestContextFactory<E::Command, E::Stash>,
    E::Stash: StashMode,
{
    context: TestContext<E::Command, E::Timers, E::Stash>,
    entity: E,
    state: E::State,
    handle_result: Option<Result<(), E::Error>>,
    emitted_events: Vec<E::Event>,
    ask_result: Option<Result<R, E::Error>>,
}

impl<E, R> EntityFixture<E, R>
where
    E: EventSourced,
    E::Command: Send + 'static,
    E::Event: Clone,
    E::Timers: Send + 'static + TestContextFactory<E::Command, E::Stash>,
    E::Stash: StashMode,
{
    pub fn new(entity: E) -> Self {
        let context = E::Timers::create();
        let state = entity.init().expect("entity must be initialised");
        Self {
            context,
            entity,
            state,
            handle_result: None,
            emitted_events: Vec::default(),
            ask_result: None,
        }
    }

    pub fn given(self, events: impl Into<Vec<E::Event>>) -> Self {
        let Self {
            context,
            entity,
            mut state,
            handle_result,
            emitted_events,
            ask_result,
        } = self;

        for event in events.into() {
            state = entity.apply(state, event);
        }

        Self {
            context,
            entity,
            state,
            handle_result,
            emitted_events,
            ask_result,
        }
    }

    pub fn given_event(self, event: E::Event) -> Self {
        self.given(vec![event])
    }

    pub fn then_state(self, assert_state: impl FnOnce(&E::State)) -> Self
    where
        E::State: std::fmt::Debug,
    {
        match self.handle_result {
            Some(Ok(_)) => assert_state(&self.state),
            Some(Err(ref e)) => panic!("when failed; expected Ok, got error: {e:?}"),
            None => panic!("when not executed"),
        }
        self
    }

    pub fn then_ok_without_events(self) -> Self
    where
        E::Event: PartialEq + std::fmt::Debug,
    {
        match self.handle_result {
            Some(Ok(_)) => {
                let events = &self.emitted_events;
                assert!(events.is_empty(), "expected no events, got {events:#?}");
            }
            Some(Err(ref e)) => panic!("when failed; expected Ok, got error: {e:?}"),
            None => panic!("when not executed"),
        }
        self
    }

    pub fn then_reply(self, assert_reply: impl FnOnce(&Result<R, E::Error>)) -> Self
    where
        E::State: std::fmt::Debug,
    {
        match &self.ask_result {
            Some(reply) => assert_reply(&reply),
            None => panic!("then_reply: expected reply, got None"),
        }
        self
    }

    pub fn then_error(self, assert: impl FnOnce(&E::Error)) -> Self
    where
        E::Error: std::fmt::Debug,
    {
        match &self.handle_result {
            Some(Ok(_)) => panic!("when succeeded; expected error"),
            Some(Err(actual)) => assert(actual),
            None => panic!("when not executed"),
        }
        self
    }

    pub fn state(&self) -> &E::State {
        &self.state
    }

    pub fn context(&mut self) -> &mut TestContext<E::Command, E::Timers, E::Stash> {
        &mut self.context
    }

    pub fn when_tell(self, command: E::Command) -> Self {
        self.when_incoming(Incoming::Message(command))
    }

    pub fn when_tell_hosted<M>(self, command: M) -> Self
    where
        E: EventSourced<Command = Hosted<M>>,
    {
        self.when_tell(Hosted::Message(command))
    }

    pub fn when_ask(
        self,
        make_message: impl FnOnce(ReplyTo<Result<R, E::Error>>) -> E::Command,
    ) -> Self
    where
        E::Error: Send + 'static,
        R: Send + 'static,
    {
        let mut asker = TestContext::<Result<R, E::Error>>::new();
        let reply_to = asker.context().reply_to(|result| result);

        let message = make_message(reply_to);
        let mut me = self.when_incoming(Incoming::Message(message));

        me.ask_result = match asker.take_incoming().into_iter().next() {
            Some(Incoming::Message(result)) => Some(result),
            None => None,
            _ => panic!("when_ask: unexpected incoming message"),
        };

        me
    }

    pub fn when_ask_hosted<M>(
        self,
        make_message: impl FnOnce(ReplyTo<Result<R, E::Error>>) -> M,
    ) -> Self
    where
        E: EventSourced<Command = Hosted<M>>,
        E::Error: Send + 'static,
        R: Send + 'static,
    {
        self.when_ask(|reply_to| Hosted::Message(make_message(reply_to)))
    }

    fn when_incoming(mut self, incoming: Incoming<E::Command>) -> Self {
        let result = self
            .entity
            .handle(self.context.context(), incoming, &self.state);

        self.emitted_events = result
            .as_ref()
            .ok()
            .map(|effect| effect.events().to_vec())
            .unwrap_or_default();

        match result {
            Ok(effect) => {
                let settlement = testing::settle(&self.entity, self.state, effect);
                self.state = settlement.state;
                self.handle_result = Some(Ok(()));
            }
            Err(error) => {
                self.handle_result = Some(Err(error));
            }
        }

        self
    }
}
