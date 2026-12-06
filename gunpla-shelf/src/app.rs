use fission::prelude::*;
use serde::{Deserialize,serialize};
#[derive(Default, Debug, Clone,Copy, PartialEq,Eq,Deserialize,Serialize)]

enum MountingState {
    #[default]
    NotMounted,
    InMounting,
    Mounted,
}
#[derive(Default, Debug, Clone,PartialEq,Eq,Deserialize,Serialize)]
struct Gunpla {
    name: String,
    state: MountingState,
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct CounterState {
    gunpla_collection: Vec<Gunpla>,
    selected: usize,
}

impl Default for CounterState {
    fn default() -> Self {
        Self {
            gunpla_collection: vec![Gunpla {
                name: String::from("HG Light-Type Guncannon"),
                state: MountingState::NotMounted,
            },
                               Gunpla {
                                   name: String::from("second test kit"),
                                   state: MountingState::NotMounted,
                               },
            ],
            selected: 0,
            }
        }
    }

impl GlobalState for CounterState {}

fission_component! {
    #[derive(Default)]
    KitRow<CounterState> {
        props {
            index: usize,
            name: String,
        }
    }

    view(row, state, _cx) => Button(
        child: Text(row.name.clone()),
        key: "select",
        on_press: reduce {
            state.selected = row.index;
        },
    )
}
fission_component! {
    pub CounterApp<CounterState> |_props, state, cx| {
        let tokens = &cx.view.env().theme.tokens;
    } =>
    Container(
        Column(
            gap: tokens.spacing.l,
            children: [
            for (index, kit) in state.gunpla_collection.iter().enumerate() {
                KitRow(key: index, index: index, name: kit.name.clone())
            },
                Text(state.gunpla_collection[state.selected].name.clone())
                .size(tokens.typography.heading1_size),
                Text(match state.gunpla_collection[state.selected].state {
                    MountingState::NotMounted => "Not mounted",
                    MountingState::InMounting => "In-mount",
                    MountingState::Mounted => "Mounted",
                }),
                Button(
                    child: Text("Next phase"),
                    key: "increment",
                    on_press: |_, state, _cx| {
                        state.gunpla_collection[state.selected].state = match state.gunpla_collection[state.selected].state {
                            MountingState::NotMounted => MountingState::InMounting,
                            MountingState::InMounting => MountingState::Mounted,
                            MountingState::Mounted => MountingState::InMounting,
                        };
                    },
                )
                .semantics_identifier("counter.increment"),
        ],
    ),
        )
    .padding_all(tokens.spacing.xl)
    .width_length(Length::percent(100.0))
    .height_length(Length::percent(100.0))
    .bg(tokens.colors.background)
}
