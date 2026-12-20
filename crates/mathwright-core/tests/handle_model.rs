//! Explicit-state model of engine limits, cache and Scene snapshot lifecycle.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use stateright::{Checker, Model, Property};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Lifecycle {
    Open,
    Closed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct SceneSnapshot {
    limits_generation: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct State {
    lifecycle: Lifecycle,
    limits_generation: u8,
    cache_generation: Option<u8>,
    scene: Option<SceneSnapshot>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Action {
    Layout,
    ClearCache,
    SetLimits,
    Close,
    DeserializeScene,
    SerializeScene,
    RenderScene,
    DestroyScene,
}

struct EngineProtocol;

impl Model for EngineProtocol {
    type State = State;
    type Action = Action;

    fn init_states(&self) -> Vec<Self::State> {
        vec![State {
            lifecycle: Lifecycle::Open,
            limits_generation: 0,
            cache_generation: None,
            scene: None,
        }]
    }

    fn actions(&self, state: &Self::State, actions: &mut Vec<Self::Action>) {
        match state.lifecycle {
            Lifecycle::Open => {
                actions.push(Action::Layout);
                actions.push(Action::ClearCache);
                if state.limits_generation < 2 {
                    actions.push(Action::SetLimits);
                }
                actions.push(Action::Close);
                actions.push(Action::DeserializeScene);
            }
            Lifecycle::Closed => {}
        }
        if state.scene.is_some() {
            actions.push(Action::SerializeScene);
            actions.push(Action::RenderScene);
            actions.push(Action::DestroyScene);
        }
    }

    fn next_state(&self, state: &Self::State, action: Self::Action) -> Option<Self::State> {
        let mut next = state.clone();
        match action {
            Action::Layout if state.lifecycle == Lifecycle::Open => {
                next.cache_generation = Some(state.limits_generation);
            }
            Action::ClearCache if state.lifecycle == Lifecycle::Open => {
                next.cache_generation = None;
            }
            Action::SetLimits
                if state.lifecycle == Lifecycle::Open && state.limits_generation < 2 =>
            {
                next.limits_generation += 1;
                next.cache_generation = None;
            }
            Action::Close if state.lifecycle == Lifecycle::Open => {
                next.lifecycle = Lifecycle::Closed;
                next.cache_generation = None;
            }
            Action::DeserializeScene if state.lifecycle == Lifecycle::Open => {
                next.scene = Some(SceneSnapshot {
                    limits_generation: state.limits_generation,
                });
            }
            Action::SerializeScene | Action::RenderScene if state.scene.is_some() => {}
            Action::DestroyScene if state.scene.is_some() => {
                next.scene = None;
            }
            _ => return None,
        }
        Some(next)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always(
                "cache matches active limits",
                |_: &EngineProtocol, state: &State| {
                    state
                        .cache_generation
                        .is_none_or(|generation| generation == state.limits_generation)
                },
            ),
            Property::always(
                "closed engine has no cache",
                |_: &EngineProtocol, state: &State| {
                    state.lifecycle == Lifecycle::Open || state.cache_generation.is_none()
                },
            ),
            Property::always(
                "scene snapshots never refer to future limits",
                |_: &EngineProtocol, state: &State| {
                    state
                        .scene
                        .is_none_or(|scene| scene.limits_generation <= state.limits_generation)
                },
            ),
            Property::sometimes(
                "scene survives engine close",
                |_: &EngineProtocol, state: &State| {
                    state.lifecycle == Lifecycle::Closed && state.scene.is_some()
                },
            ),
            Property::sometimes(
                "scene snapshot remains older than updated limits",
                |_: &EngineProtocol, state: &State| {
                    state
                        .scene
                        .is_some_and(|scene| scene.limits_generation < state.limits_generation)
                },
            ),
        ]
    }
}

#[test]
fn explicit_state_model_checks_engine_cache_and_scene_lifecycle() {
    let checker = EngineProtocol.checker().spawn_bfs().join();
    checker.assert_properties();
    assert!(
        checker.state_count() > 10,
        "expected a non-trivial explored state space"
    );
}
