use tellus::{
    Effect, EventSourced, Hosted, Incoming, ReplyTo, StashMode, Stashed, Timed, TimerMode,
    Unstashed, Untimed, testing::TestContext,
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

pub struct EntityFixture<E, M = E::Command>
where
    E: EventSourced,
    E::Command: Send + 'static,
    E::Timers: Send + 'static + TestContextFactory<M, E::Stash>,
    E::Stash: StashMode,
    M: Send + 'static, // message type of the TestContext
{
    context: TestContext<M, E::Timers, E::Stash>,
    entity: E,
    state: E::State,
    when_result: Option<Result<Effect<E>, E::Error>>,
}

impl<E, M> EntityFixture<E, M>
where
    E: EventSourced,
    E::Command: Send + 'static,
    E::Timers: Send + 'static + TestContextFactory<M, E::Stash>,
    E::Stash: StashMode,
    M: Send + 'static,
{
    pub fn new(entity: E) -> Self {
        let context = E::Timers::create();
        let state = entity.init().expect("entity must be initialised");
        Self {
            context,
            entity,
            state,
            when_result: None,
        }
    }

    pub fn given(self, events: impl Into<Vec<E::Event>>) -> Self {
        let Self {
            context,
            mut state,
            entity,
            when_result,
        } = self;

        for event in events.into() {
            state = entity.apply(state, event);
        }

        Self {
            context,
            entity,
            state,
            when_result,
        }
    }

    pub fn given_event(self, event: E::Event) -> Self {
        self.given(vec![event])
    }

    pub fn then(self, assert: impl FnOnce(&E::State)) -> Self
    where
        E::State: std::fmt::Debug,
    {
        match self.when_result {
            Some(Ok(_)) => assert(&self.state),
            Some(Err(ref e)) => panic!("when failed; expected Ok, got error: {e:?}"),
            None => panic!("when not executed"),
        }
        self
    }

    pub fn then_error(self, assert: impl FnOnce(&E::Error)) -> Self
    where
        E::Error: std::fmt::Debug,
    {
        match &self.when_result {
            Some(Ok(_)) => panic!("when succeeded; expected error"),
            Some(Err(actual)) => assert(actual),
            None => panic!("when not executed"),
        }
        self
    }

    pub fn state(&self) -> &E::State {
        &self.state
    }

    pub fn context(&mut self) -> &mut TestContext<M, E::Timers, E::Stash> {
        &mut self.context
    }
}

impl<E> EntityFixture<E, E::Command>
where
    E: EventSourced,
    E::Command: Send + 'static,
    E::Event: Clone,
    E::Timers: Send + 'static + TestContextFactory<E::Command, E::Stash>,
    E::Stash: StashMode,
{
    pub fn when_tell(self, command: E::Command) -> Self {
        self.when_incoming(Incoming::Message(command))
    }

    pub fn when_tell_hosted<M>(self, command: M) -> Self
    where
        E: EventSourced<Command = Hosted<M>>,
    {
        self.when_tell(Hosted::Message(command))
    }

    pub fn when_ask<R>(
        self,
        make_message: impl FnOnce(ReplyTo<Result<R, E::Error>>) -> E::Command,
    ) -> Self
    where
        E::Error: 'static,
        R: 'static,
    {
        let reply_to = self
            .context
            .context()
            .reply_to(|_result| unreachable!("test fixture does not expect replies"));
        let message = make_message(reply_to);
        self.when_incoming(Incoming::Message(message))
    }

    pub fn when_ask_hosted<M, R>(
        self,
        make_message: impl FnOnce(ReplyTo<Result<R, E::Error>>) -> M,
    ) -> Self
    where
        E: EventSourced<Command = Hosted<M>>,
        E::Error: 'static,
        R: 'static,
    {
        self.when_ask(|reply_to| Hosted::Message(make_message(reply_to)))
    }

    fn when_incoming(mut self, incoming: Incoming<E::Command>) -> Self {
        let result = self
            .entity
            .handle(self.context.context(), incoming, &self.state);

        let events = result
            .as_ref()
            .ok()
            .map(|effect| effect.events().to_vec())
            .unwrap_or_default();

        self.when_result = Some(result);
        self.given(events)
    }
}
