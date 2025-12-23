use yew::prelude::*;
use yew_router::prelude::*;

use crate::pages::root::RootPage;

pub mod components;
pub mod pages;
pub mod util;

#[derive(Routable, PartialEq, Eq, Clone, Debug)]
pub enum Route {
    #[at("/")]
    Root,
}

fn switch(routes: Route) -> Html {
    match routes {
        Route::Root => {
            html! { <RootPage /> }
        },
    }
}

#[function_component]
pub fn App() -> Html {
    html! {
        <BrowserRouter>
            <Switch<Route> render={switch} />
        </BrowserRouter>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}