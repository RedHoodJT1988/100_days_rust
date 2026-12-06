use yew::prelude::*;
use serde::{Deserialize, Serialize};
use gloo_net::http:Request;

#[derive(Clone, Deserialize, Serialize, PartialEq, Debug)]
struct Todo {
    id: i32,
    title: String,
    completed: bool,
}

#[function_component(App)]
fn app() -> Html {
    let todos = use_state(|| vec![]);
    let loading = use_state(|| true);

    {
        let todos = todos.clone();
        let loading = loading.clone();
        use_effect_with_deps(
            move |_| {
                wasm_bindgen_futures::spawn_local(async move {
                    match Request::get("http://localhost:8080/todos")
                        .send()
                        .await
                        .and_then(|res| res.json::<Vec<Todo>>())
                        .await
                    {
                        Ok(data) => {
                            todos.set(data);
                            loading.set(false);
                        }
                        Err(_) => {
                            gloo_console::error!("Failed to fetch todos");
                        }
                    }
                });
                || ()
            },
            (),
        );
    }

    html! {
        <div style="font-family: sans-serif; padding: 2em;">
            <h1>{ "📝 Yew Todo App" }</h1>
            if *loading {
                <p>{ "Loading..." }</p>
            } else {
                <ul>
                    { for todos.iter().map(|todo| html! {
                        <li key={todo.id}>
                            { format!("{} - {}", todo.title, if todo.completed { "✅" } else { "❌" }) }
                        </li>
                    })}
                </ul>
            }
        </div>
    }
}