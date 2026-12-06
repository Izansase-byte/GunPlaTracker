use fission::prelude::*;
use serde::{Deserialize,Serialize};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CatalogKit {
    id: String,
    name_en: String,
    name_jp: String,
    brand: String,
    series: String,
}

static CATALOG: std::sync::OnceLock<Vec<CatalogKit>> = std::sync::OnceLock::new();

fn save_collection(collection: &[Gunpla]) {
    let result = serde_json::to_string_pretty(collection)
        .map_err(std::io::Error::other)
        .and_then(|json| std::fs::write("gunpla.json", json));

    if let Err(error) = result {
        eprintln!("Failed to save collection: {}", error);
    }
}

fn load_catalog() -> serde_json::Result<Vec<CatalogKit>> {
    serde_json::from_slice(include_bytes!("products.json"))
}

fn search_catalog<'a>(catalog: &'a [CatalogKit], query: &str) -> Vec<&'a CatalogKit> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }

    catalog
    .iter()
    .filter(|kit| {
        kit.name_en.to_lowercase().contains(&query)
        || kit.name_jp.contains(&query)
    })
        .take(20)
        .collect()
}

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
    #[serde(default)]
    catalog_id: Option<String>,
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct CounterState {
    gunpla_collection: Vec<Gunpla>,
    selected: usize,
    catalog_query: String,
}

impl Default for CounterState {
    fn default() -> Self {
        if let Ok(json) = std::fs::read_to_string("gunpla.json") {
            match serde_json::from_str::<Vec<Gunpla>>(&json) {
                Ok(collection) if !collection.is_empty() => {
                return Self {
                gunpla_collection: collection,
                selected: 0,
                    catalog_query: String::new(),
                };
                },
                Ok(_) => eprintln!("The saved collection is empty"),
                Err(error) => eprintln!("Failed to read the JSON: {}", error),
            }
        }
        Self {
            gunpla_collection: vec![Gunpla {
                name: String::from("HG Light-Type Guncannon"),
                state: MountingState::NotMounted,
                catalog_id: None,
            },
                               Gunpla {
                                   name: String::from("second test kit"),
                                   state: MountingState::NotMounted,
                                   catalog_id: None,
                               },
            ],
            selected: 0,
            catalog_query: String::new(),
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
    #[derive(Default)]
    CatalogRow<CounterState> {
        props {
            id: String,
            name:String,
        }
    }

    view(row, state, _cx) => Button(
        child: Text(format!("Add {}", row.name)),
        key: "add",
        on_press: reduce {
            state.gunpla_collection.push(Gunpla {
                catalog_id: Some(row.id.clone()),
                name: row.name.clone(),
                state: MountingState::NotMounted,
            });
            state.selected = state.gunpla_collection.len() - 1;
            state.catalog_query.clear();
            save_collection(&state.gunpla_collection);
        },
    )
}
fission_component! {
    pub CounterApp<CounterState> |_props, state, cx| {
        let tokens = &cx.view.env().theme.tokens;
        let catalog = CATALOG.get_or_init(|| {
        load_catalog().unwrap_or_else(|error| {
            eprintln!("Failed to load the catalog: {}", error);
            Vec::new()
        })
            });
        let results = search_catalog(catalog, &state.catalog_query);
    } =>
    Container(
        Column(
            gap: tokens.spacing.l,
            children: [
                TextInput(label: Some("Buscar Gunpla".into()), bind: state.catalog_query),
                for kit in results {
                    CatalogRow(key: kit.id.clone(),id: kit.id.clone(), name: kit.name_en.clone())
                },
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
                        save_collection(&state.gunpla_collection);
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
