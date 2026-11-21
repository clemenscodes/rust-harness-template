# The spawner

The spawner starts the task of the actor of a repository on the runtime of its platform: natively the
current runtime of tokio, whose absence is the error of `Repository::try_from(())`, and in the browser
the event loop of the page through `wasm_bindgen_futures::spawn_local`.
