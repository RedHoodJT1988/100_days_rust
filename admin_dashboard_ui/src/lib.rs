use yew::prelude::*;
use gloo_timers::callback::Timeout;

#[derive(Clone, PartialEq)]
struct Metrics {
    users: u32,
    order: u32,
    revenue: f64,
}

#[function_component(MetricCard)]
fn metric_card(props: &Properties) -> Html {
    let label = props.children.iter().next().unwrap();
    let value = props.children.iter().nth(1).unwrap();

    html! {
        <div style="padding: 1em; border-radius: 8px; background: #f4f4f4; width: 30%; margin: 1%;">
            <h3>{ label }</h3>
            <p style="font-size: 1.4em; font-weight: bold;">{ value }</p>
        </div>
    }
}

#[function_component(App)]
fn app() -> Html {
    let data = use_state(|| Metrics {
        users: 0,
        order: 0,
        revenue: 0.0,
    });

    {
        let data = data.clone();
        use_effect(move || {
            Timeout::new(1000, move || {
                data.set(Metrics {
                    users: 1324,
                    orders: 768,
                    revenue: 125430.75,
                });
            })
            .forget();
            || ()
        });
    }

    html! {
        <div style="font-family: sans-serif; padding: 2em;">
            <h1>{ "📊 Admin Dashboard" }</h1>
            <div style="display: flex; justify-content: space-between;">
                <MetricCard>
                    { "Users" } { format!("{}", data.users) }
                </MetricCard>
                <MetricCard>
                    { "Orders" } { format!("{}", data.orders) }
                </MetricCard>
                <MetricCard>
                    { "Revenue" } { format!("{}", data.revenue) }
                </MetricCard>
            </div>
        </div>
    }
}