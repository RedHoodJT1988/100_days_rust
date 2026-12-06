use yew::prelude::*;
use gloo_net::http::Request;
use serde::Deserialize;
 
#[derive(Deserialize, Debug, Clone, PartialEq)]
struct WeatherData {
    name: String,
    main: Main,
    weather: Vec<Weather>,
}
 
#[derive(Deserialize, Debug, Clone, PartialEq)]
struct Main {
    temp: f64,
    humidity: u8,
}
 
#[derive(Deserialize, Debug, Clone, PartialEq)]
struct Weather {
    description: String,
}
 
#[function_component(App)]
fn app() -> Html {
    let city = use_state(|| "London".to_string());
    let weather = use_state(|| None::<WeatherData>);
    let input = use_state(|| city.to_string());
 
    let on_input = {
        let input = input.clone();
        Callback::from(move |e: InputEvent| {
            let val = e.target_unchecked_into::<web_sys::HtmlInputElement>().value();
            input.set(val);
        })
    };
 
    let on_click = {
        let city = city.clone();
        let input = input.clone();
        Callback::from(move |_| city.set((*input).clone()))
    };
 
    {
        let weather = weather.clone();
        let city = city.clone();
        use_effect_with_deps(
            move |city_name| {
                let city = city_name.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let url = format!(
                        "https://api.openweathermap.org/data/2.5/weather?q={}&units=metric&appid=YOUR_API_KEY",
                        city
                    );
                    if let Ok(res) = Request::get(&url).send().await {
                        if let Ok(data) = res.json::<WeatherData>().await {
                            weather.set(Some(data));
                        }
                    }
                });
                || ()
            },
            city.clone(),
        );
    }
 
    html! {
        <div style="font-family: sans-serif; text-align: center; padding-top: 2em;">
            <h1>{ "🌦️ Weather Dashboard" }</h1>
            <input value={(*input).clone()} oninput={on_input} placeholder="Enter city..." />
            <button onclick={on_click}>{ "Get Weather" }</button>
 
            {
                if let Some(data) = &*weather {
                    html! {
                        <div style="margin-top: 2em;">
                            <h2>{ format!("Weather in {}", data.name) }</h2>
                            <p>{ format!("🌡️ Temp: {:.1}°C", data.main.temp) }</p>
                            <p>{ format!("💧 Humidity: {}%", data.main.humidity) }</p>
                            <p>{ format!("🌤️ Description: {}", data.weather[0].description) }</p>
                        </div>
                    }
                } else {
                    html! { <p>{ "🔄 Loading or no data yet..." }</p> }
                }
            }
        </div>
    }
}
