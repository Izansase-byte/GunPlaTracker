use fission::prelude::*;
use serde::{Deserialize, Serialize};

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

fn copy_photo(source: &std::path::Path) -> std::io::Result<String> {
    let extension = source.extension().and_then(|ext|ext.to_str()).unwrap_or("jpg");
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(std::io::Error::other)?
        .as_nanos();

    std::fs::create_dir_all("photos")?;
    let destination = format!("photos/{timestamp}.{extension}");
    std::fs::copy(source, &destination)?;
    Ok(destination)
}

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
        .filter(|kit| kit.name_en.to_lowercase().contains(&query) || kit.name_jp.contains(&query))
        .take(20)
        .collect()
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
enum MountingState {
    #[default]
    NotMounted,
    InMounting,
    Mounted,
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
struct Gunpla {
    name: String,
    state: MountingState,
    #[serde(default)]
    catalog_id: Option<String>,
    #[serde(default)]
    photo_path: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CounterState {
    gunpla_collection: Vec<Gunpla>,
    selected: usize,
    catalog_query: String,
    confirming_removal:bool,
    show_mounted_only: bool,
}

impl Default for CounterState {
    fn default() -> Self {
        if let Ok(json) = std::fs::read_to_string("gunpla.json") {
            match serde_json::from_str::<Vec<Gunpla>>(&json) {
                Ok(collection) => {
                    return Self {
                        gunpla_collection: collection,
                        selected: 0,
                        catalog_query: String::new(),
                        confirming_removal: false,
                        show_mounted_only: false,
                    };
                }
                Err(error) => eprintln!("Failed to read the JSON: {}", error),
            }
        }
        Self {
            gunpla_collection: vec![
                Gunpla {
                    name: String::from("HG Light-Type Guncannon"),
                    state: MountingState::NotMounted,
                    catalog_id: None,
                    photo_path: None,
                },
                Gunpla {
                    name: String::from("second test kit"),
                    state: MountingState::NotMounted,
                    catalog_id: None,
                    photo_path: None,
                },
            ],
            selected: 0,
            catalog_query: String::new(),
            confirming_removal: false,
            show_mounted_only: false,
        }
    }
}

impl CounterState {

    fn choose_photo(&mut self) {
        let Some(kit) = self.gunpla_collection.get_mut(self.selected) else {
            return;
        };

        let Some(source) = rfd::FileDialog::new()
        .add_filter("photo", &["png", "jpg", "jpeg"])
        .pick_file()
        else {
            return;
        };

        match copy_photo(&source) {
            Ok(path) => {
                kit.photo_path = Some(path);
                save_collection(&self.gunpla_collection);
            }
            Err(error) => eprintln!("Failed to copy photo: {}", error),
        }
    }

    fn remove_selected_kit(&mut self) {
        if self.selected < self.gunpla_collection.len() {
            self.gunpla_collection.remove(self.selected);
            let last_index = self.gunpla_collection.len().saturating_sub(1);
            self.selected = self.selected.min(last_index);
            save_collection(&self.gunpla_collection);
        }
        self.confirming_removal = false;
    }
    fn set_mounting_state(&mut self, state: MountingState) {
        if let Some(kit) = self.gunpla_collection.get_mut(self.selected) {
            kit.state = state;
            save_collection(&self.gunpla_collection);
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
                photo_path: None,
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
                Button(
                    child: Text(if state.show_mounted_only {
                        "Show everything"
                    } else {
                        "Show only mounted kits"
                    }),
                    key: "toogle_mounted_filter",
                    on_press: |_, state, _cx| {
                        state.show_mounted_only = !state.show_mounted_only;
                    },
                ),
                for (index,kit) in state.gunpla_collection.iter().enumerate().filter(|(_,kit)| {
                    !state.show_mounted_only || kit.state == MountingState::Mounted
                }) {
                    KitRow(key: index, index: index, name: kit.name.clone())
                },

            if state.gunpla_collection.is_empty() {
                    Text("Your collection is empty")
                } else {
                    Column(children: [

                        Text(state.gunpla_collection[state.selected].name.clone())
                .size(tokens.typography.heading1_size),
                Text(match state.gunpla_collection[state.selected].state {
                    MountingState::NotMounted => "Not mounted",
                    MountingState::InMounting => "In progress",
                    MountingState::Mounted => "Mounted",
                }),
                        if let Some(path) = &state.gunpla_collection[state.selected].photo_path {
                            Image::file(path.clone()).size(240.0, 180.0)
                        },
                        Button(
                            child: Text("Choose a photo"),
                            key: "choose_photo",
                            on_press: |_, state, _cx| state.choose_photo(),
                        ),
                Button(
                    child: Text("Not mounted"),
                    key: "set_not_mounted",
                    on_press: |_, state,_cx| {
                        state.set_mounting_state(MountingState::NotMounted);
                    },
                ),
                Button(
                    child: Text("In progress"),
                    key: "set_in_progress",
                    on_press: |_, state,_cx| {
                        state.set_mounting_state(MountingState::InMounting);
                    },

                ),
                Button(
                    child: Text("Mounted"),
                    key: "set_mounted",
                    on_press: |_, state,_cx| {
                        state.set_mounting_state(MountingState::Mounted);
                    },
                ),

                    ])
                },
                if state.confirming_removal {
                    Column(children: [
                        Text("Remove this kit from your collection ?"),
                        Button(
                            child: Text("Confirm removal"),
                            key: "confirm_removal",
                            on_press: |_, state,_cx| state.remove_selected_kit(),
                        ),
                        Button(
                            child: Text("Cancel"),
                            key: "cancel_removal",
                            on_press: |_, state,_cx| state.confirming_removal = false,
                        )
                    ])
                } else {
                    Button(
                        child: Text("Remove kit"),
                        key: "request_removal",
                        on_press: |_, state,_cx| state.confirming_removal = true,
                    )
                },
        ]))
    .padding_all(tokens.spacing.xl)
    .width_length(Length::percent(100.0))
    .height_length(Length::percent(100.0))
    .bg(tokens.colors.background)
}
