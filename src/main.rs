//! This example showcases how to use the `axum-session-auth` crate with Dioxus fullstack.
//! We add the `auth::Session` extractor to our server functions to get access to the current user session.
//!
//! To initialize the axum router, we use `dioxus::serve` to spawn a custom axum server that creates
//! our database, session store, and authentication layer.
//!
//! The `.serve_dioxus_application` method is used to mount our Dioxus app as a fallback service to
//! handle HTML rendering and static assets.
//!
//! We easily share the "permissions" between the server and client by using a `HashSet<String>`
//! which is serialized to/from JSON automatically by the server function system.

#[cfg(feature = "server")]
use auth::auth::*;
use auth::server_fn::{delete_user, get_permissions, get_user_name, login, logout, register};
use dioxus::{
    logger::tracing::{self, Level},
    prelude::*,
};

fn main() {
    dioxus::logger::init(Level::INFO).expect("failed to init logger");
    tracing::info!("Rendering app!");
    // On the client, we simply launch the app as normal, taking over the main thread
    #[cfg(not(feature = "server"))]
    dioxus::launch(app);

    // On the server, we can use `dioxus::serve` to create a server that serves our app.
    //
    // The `serve` function takes a closure that returns a `Future` which resolves to an `axum::Router`.
    //
    // We return a `Router` such that dioxus sets up logging, hot-reloading, devtools, and wires up the
    // IP and PORT environment variables to our server.
    #[cfg(feature = "server")]
    dioxus::serve(|| async {
        use ::auth::db::get_db;
        use axum_session::{SessionConfig, SessionLayer, SessionStore};
        use axum_session_auth::AuthConfig;
        use axum_session_sqlx::SessionSqlitePool;

        // Create an in-memory SQLite database and set up our tables
        /* let db = SqlitePoolOptions::new()
        .max_connections(20)
        .connect_with("sqlite::memory:".parse()?)
        .await?; */

        let pool = get_db().await;

        // Create an axum router that dioxus will attach the app to
        Ok(dioxus::server::router(app)
            .layer(
                AuthLayer::new(Some(pool.clone()))
                    .with_config(AuthConfig::<i64>::default().with_anonymous_user_id(Some(1))),
            )
            .layer(SessionLayer::new(
                SessionStore::<SessionSqlitePool>::new(
                    Some(pool.clone().into()),
                    SessionConfig::default().with_table_name("test_table"),
                )
                .await?,
            )))
    });
}

fn app() -> Element {
    // current session info
    let mut user_name = use_action(get_user_name);
    let mut permissions = use_action(get_permissions);
    let mut logout = use_action(logout);
    // login
    let mut login_username = use_signal(|| String::new());
    let mut login_password = use_signal(|| String::new());
    let mut answer_login = use_signal(|| String::new());
    // register
    let mut register_username = use_signal(|| String::new());
    let mut register_password = use_signal(|| String::new());
    let mut answer_register = use_signal(|| String::new());
    // delete
    let mut delete_username = use_signal(|| String::new());
    let delete_password = use_signal(|| String::new());
    let mut answer_delete = use_signal(|| String::new());

    let fetch_new = move |_| async move {
        user_name.call().await;
        permissions.call().await;
    };

    rsx! {
        div {
            button {
                onclick: move |_| async move {
                    logout.call().await;
                },
                "Logout"
            }
            button { onclick: fetch_new, "Fetch User Info" }
            div {
                div { "username: " }
                input {
                    r#type: "text",
                    value: login_username,
                    oninput: move |e| login_username.set(e.value()),
                }
            }
            div {
                div { "password: " }
                input {
                    r#type: "password",
                    value: login_password,
                    oninput: move |e| login_password.set(e.value()),
                }
            }
            button {
                onclick: move |_| async move {
                    match login(login_username(), login_password(), false).await{
                        Ok(()) => {
                            answer_login.set(format!("{} is logged", login_username()));
                        },
                        Err(e) => {
                            answer_login.set(format!("{}", e));
                        }
                    }
                },
                "new login"
            }
            label { "{answer_login()}" }
            div {
                div { "register username: " }
                input {
                    r#type: "text",
                    value: register_username,
                    oninput: move |e| register_username.set(e.value()),
                }
            }
            div {
                div { "register_password: " }
                input {
                    r#type: "password",
                    value: register_password,
                    oninput: move |e| register_password.set(e.value()),
                }
            }
            button {
                onclick: move |_| async move {
                    match register(register_username(), register_password(), false).await{
                        Ok(()) => {
                            answer_register.set(format!("{} is registered", register_username()));
                        },
                        Err(e) => {
                            answer_register.set(format!("{}", e));
                        }
                    }
                },
                "new register"
            }
            label { "{answer_register()}" }
            div {
                div { "delete username: " }
                input {
                    r#type: "text",
                    value: delete_username,
                    oninput: move |e| delete_username.set(e.value()),
                }
            }
            button {
                onclick: move |_| async move {
                    match delete_user(delete_username(), delete_password(), false).await{
                        Ok(()) => {
                            answer_delete.set(format!("{} is deleted", answer_delete()));
                        },
                        Err(e) => {
                            answer_delete.set(format!("{}", e));
                        }
                    }
                },
                "delete user"
            }
            label { "{answer_delete()}" }

            pre { "User name: {user_name.value():?}" }
            pre { "Permissions: {permissions.value():?}" }
        }
    }
}
