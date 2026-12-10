use askama::Template;
use axum::{Form, response::Response};
use portal::{Page, PortalCx, Toast};
use serde::Deserialize;

const BUTTONS_CODE: &str = r#"<button type="submit">Save changes</button>
<button type="submit" class="secondary">Run now</button>
<button type="submit" class="outline">Export</button>
<button type="submit" class="secondary outline">Cancel</button>

<!-- Destructive: red, filled or outlined -->
<button type="submit" class="danger">Delete host</button>
<button type="submit" class="danger outline">Delete</button>

<button type="submit" disabled>Saving…</button>

<!-- Joined into one control -->
<div role="group">
  <button type="submit" name="range" value="1h" class="secondary outline">1 hour</button>
  <button type="submit" name="range" value="24h" class="secondary outline">24 hours</button>
  <button type="submit" name="range" value="7d" class="secondary outline">7 days</button>
</div>"#;

const INPUTS_CODE: &str = r#"<label>
  Hostname
  <input name="hostname" required autocomplete="off">
</label>

<label>
  Role
  <select name="role">
    <option>Storage</option>
    <option>CI runners</option>
  </select>
</label>

<label>
  <input type="checkbox" name="nightly" checked>
  Back up nightly
</label>

<label>
  <input type="checkbox" role="switch" name="maintenance">
  Maintenance mode
</label>

<!-- A field that's wrong says why, right beneath it -->
<label>
  Port
  <input name="port" value="99999" aria-invalid="true" aria-describedby="port-help">
  <small id="port-help">Ports run from 1 to 65535.</small>
</label>"#;

#[derive(Template)]
#[template(path = "forms/buttons.html")]
struct Buttons {
    buttons_code: &'static str,
}

pub(crate) async fn buttons(cx: PortalCx) -> Response {
    cx.page(
        Page::new("Buttons").crumb("Forms"),
        Buttons {
            buttons_code: BUTTONS_CODE,
        },
    )
}

/// The button pressed, by its value.
#[derive(Deserialize)]
pub(crate) struct PressForm {
    #[serde(default)]
    button: String,
}

/// Says which button was pressed, to show that each one posts.
pub(crate) async fn press(Form(form): Form<PressForm>) -> Toast {
    if form.button.is_empty() {
        Toast::info("Pressed a button.")
    } else {
        Toast::info(format!("Pressed {}.", form.button))
    }
}

#[derive(Template)]
#[template(path = "forms/inputs.html")]
struct Inputs {
    inputs_code: &'static str,
}

pub(crate) async fn inputs(cx: PortalCx) -> Response {
    cx.page(
        Page::new("Inputs").crumb("Forms"),
        Inputs {
            inputs_code: INPUTS_CODE,
        },
    )
}

#[derive(Deserialize)]
pub(crate) struct SettingsForm {
    #[serde(default)]
    hostname: String,
}

/// Pretends to save the settings form.
pub(crate) async fn save(Form(form): Form<SettingsForm>) -> Toast {
    match form.hostname.trim() {
        "" => Toast::error("Give the host a name, then save again."),
        hostname => Toast::success(format!("Saved the settings for {hostname}.")),
    }
}
