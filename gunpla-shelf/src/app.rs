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

fn load_wishlist() -> Vec<String> {
    match std::fs::read_to_string("wishlist.json") {
        Ok(json) => serde_json::from_str(&json).unwrap_or_else(|error| {
            eprintln!("Failed to read wishlist{error}");
            Vec::new()
        }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(error) => {
            eprintln!("Failed to open wishlist{error}");
            Vec::new()
        }
    }
}
fn save_wishlist(wishlist: &[String]) {
    let result = serde_json::to_string_pretty(wishlist)
        .map_err(std::io::Error::other)
        .and_then(|json| std::fs::write("wishlist.json", json));

    if let Err(error) = result {
    eprintln!("Failed to save wishlist{error}");
    }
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
    wishlist: Vec<String>,
    show_wishlist: bool,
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
                        show_wishlist: false,
                        wishlist: load_wishlist(),
                    };
                }
                Err(error) => eprintln!("Failed to read the JSON: {}", error),
            }
        }
        Self {
            gunpla_collection: Vec::new(),
            selected: 0,
            catalog_query: String::new(),
            confirming_removal: false,
            show_mounted_only: false,
            show_wishlist: false,
            wishlist: load_wishlist(),
        }
    }
}
impl MountingState {
    fn label(self) -> &'static str {
        match self {
            Self::NotMounted => "Not mounted",
            Self::InMounting => "In-mounting",
            Self::Mounted => "Mounted",
        }
    }
}
impl CounterState {

    fn remove_photo(&mut self) {
        if let Some(kit) = self.gunpla_collection.get_mut(self.selected) {
            kit.photo_path = None;
            save_collection(&self.gunpla_collection);
        }
    }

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
            selected: bool,
            photo_path: Option<String>,
            phase_label: String,
        }
    }

    view(row, state, _cx) => Button(
        child: Row(gap: 8.0, children: [
            if let Some(path) = &row.photo_path {
                Image::file(path.clone()).size(48.0,48.0)
            },
            Column(gap: 2.0, children: [
                Text(row.name.clone()),
                Text(row.phase_label.clone()).size(12.0),
            ]),
        ]),
        key: "select",
        variant: if row.selected {
            ButtonVariant::Filled
        } else {
            ButtonVariant::Ghost
        },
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

    view(row, state, _cx) => Row(gap: 4.0, children: [
        Text(row.name.clone()).max_width(260.0).wrap(true),
        Row(gap: 8.0, children: [
    Button(
        child: Text("Add"),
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
    ),
    Button(
        child: Text(if state.wishlist.contains(&row.id) {"Wishlisted-*"} else {"Want-☆"}),
        key: "toogle_wish",
            variant:ButtonVariant::Outline,
        on_press: reduce {
            if let Some(Index) = state.wishlist.iter().position(|id| id == &row.id) {
                    state.wishlist.remove(Index);
            } else {
                state.wishlist.push(row.id.clone());
            }
                save_wishlist(&state.wishlist);
        },
    ),
]),
        ])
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
        let wished_kits: Vec<_> = catalog
            .iter()
            .filter(|kit| state.wishlist.contains(&kit.id))
            .collect();
        let current_phase = state.gunpla_collection
            .get(state.selected)
            .map(|kit| kit.state)
            .unwrap_or_default();
    } =>
    Container(
        Row(
            gap: tokens.spacing.xl,
            align_items: fission::op::AlignItems::Start,
            children: [
                Container(
                    Column(gap: tokens.spacing.s, children: [
                        Button(
                    child: Text("Wishlist"),
                    key: "show_wishlist",
                    on_press: |_,state, _cx| {
                        state.show_wishlist = !state.show_wishlist;
                        state.catalog_query.clear();
                    },
                ),
                        Scroll(
                    width: Some(300.0),
                    height: Some(360.0),
                    child: Column(gap: tokens.spacing.s, children: [
                                if !state.catalog_query.trim().is_empty() && results.is_empty() {
                                    Text("No kits found")
                                },
                        TextInput(label: Some("Buscar Gunpla".into()), bind: state.catalog_query),
                for kit in results {
                    CatalogRow(key: kit.id.clone(),id: kit.id.clone(), name: kit.name_en.clone())
                },
                                if state.show_wishlist && state.catalog_query.trim().is_empty() {
                                    Column(gap: tokens.spacing.s, children: [
                                        Text("Wishlist").size(18.0),
                                        if wished_kits.is_empty() {
                                            Text("No kits in your wishlist yet")
                                        },
                                        for kit in wished_kits {
                                            CatalogRow(key: kit.id.clone(),id: kit.id.clone(), name: kit.name_en.clone())
                                        },
                                    ])
                                },
                Button(
                    child: Text(if state.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         show_mounted_only {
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
                    KitRow(key: index, index: index, name: kit.name.clone(), selected: index == state.selected,photo_path: kit.photo_path.clone(),phase_label: kit.state.label().to_owned(),)
                },
                    ]),
                ),
                    ]),
                ).width(300.0),
                Column(gap:tokens.spacing.m, children: [
                                if state.gunpla_collection.is_empty() {
                    Text("Your collection is empty")
                } else {
                    Column(gap: tokens.spacing.m, children: [

                        Text(state.gunpla_collection[state.selected].name.clone()).size(32.0),
                Text(current_phase.label()),
                        if let Some(path) = &state.gunpla_collection[state.selected].photo_path {
                                Column(gap: tokens.spacing.s, children: [
                            Image::file(path.clone()).size(440.0, 300.0),
                                    Button(
                                        child: Text("Remove photo"),
                                        key: "remove_photo",
                                        variant: ButtonVariant::Ghost,
                                        on_press: |_, state, _cx| state.remove_photo(),
                                    )
                                    ])
                        },
                        Button(
                            child: Text("Choose a photo"),
                            key: "choose_photo",
                            on_press: |_, state, _cx| state.choose_photo(),
                        ),
                Button(
                    child: Text("Not mounted"),
                    key: "set_not_mounted",
                            variant: if current_phase == MountingState::NotMounted {
                                ButtonVariant::Filled
                            } else {
                                ButtonVariant::Outline
                            },
                    on_press: |_, state,_cx| {
                        state.set_mounting_state(MountingState::NotMounted);
                    },
                ),
                Button(
                    child: Text("In progress"),
                    key: "set_in_progress",
                            variant: if current_phase == MountingState::InMounting {
                                ButtonVariant::Filled
                            } else {
                                ButtonVariant::Outline
                            },
                    on_press: |_, state,_cx| {
                        state.set_mounting_state(MountingState::InMounting);
                    },

                ),
                Button(
                    child: Text("Mounted"),
                    key: "set_mounted",
                            variant: if current_phase == MountingState::Mounted {
                                ButtonVariant::Filled
                            } else {
                                ButtonVariant::Outline
                            },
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
                            variant: ButtonVariant::Destructive,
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
                        variant: ButtonVariant::Ghost,
                        on_press: |_, state,_cx| state.confirming_removal = true,
                    )
                }
                ]).flex_grow(1.0)
            ],
        ),
        )
    .padding_all(tokens.spacing.xl)
    .width_length(Length::percent(100.0))
    .height_length(Length::percent(100.0))
    .bg(tokens.colors.background)
}
