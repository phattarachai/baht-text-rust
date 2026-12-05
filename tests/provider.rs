//! Package registration through the native application lifecycle, and the view filter.

#![cfg(feature = "minijinja")]

use laravel::foundation::ApplicationBuilder;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::view::{data, view};

fn configure(base_path: &std::path::Path) -> ApplicationBuilder {
    Application::configure()
        .for_testing(base_path)
        .with_providers(|providers| {
            providers.add(baht_text::service_provider());
        })
}

fn views(template: &str) -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    let directory = root.path().join("resources/views");
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(directory.join("page.html"), template).unwrap();
    root
}

#[laravel::test]
async fn the_filter_writes_a_decimal_field() {
    let root = views("{{ total|baht_text }} | {{ total|baht_text(unit=false) }}");
    let app = configure(root.path()).create();
    let total: Decimal = "1234.50".parse().unwrap();

    let html = app
        .scope(async move || {
            view("page", data! { total => total })
                .render()
                .unwrap()
                .as_str()
                .to_owned()
        })
        .await;

    assert_eq!(
        html,
        "หนึ่งพันสองร้อยสามสิบสี่บาทห้าสิบสตางค์ | หนึ่งพันสองร้อยสามสิบสี่จุดห้า"
    );
}

#[laravel::test]
async fn the_filter_reads_integers_floats_and_text() {
    let root = views(
        "{{ 101|baht_text }} | {{ 0.5|baht_text }} | {{ \"-1234.5\"|baht_text }} | {{ 18446744073709551615|baht_text(unit=false) }}",
    );
    let app = configure(root.path()).create();

    let html = app
        .scope(async || view("page", data! {}).render().unwrap().as_str().to_owned())
        .await;

    assert_eq!(
        html,
        "หนึ่งร้อยหนึ่งบาทถ้วน | ห้าสิบสตางค์ | ลบหนึ่งพันสองร้อยสามสิบสี่บาทห้าสิบสตางค์ | \
         สิบแปดล้านสี่แสนสี่หมื่นหกพันเจ็ดร้อยสี่สิบสี่ล้านเจ็ดหมื่นสามพันเจ็ดร้อยเก้าล้านห้าแสนห้าหมื่นหนึ่งพันหกร้อยสิบห้า"
    );
}

#[laravel::test]
async fn the_filter_prints_nothing_for_null() {
    let root = views("[{{ none|baht_text }}][{{ missing|baht_text }}]");
    let app = configure(root.path()).create();

    let html = app
        .scope(async || {
            view("page", data! { none => () })
                .render()
                .unwrap()
                .as_str()
                .to_owned()
        })
        .await;

    assert_eq!(html, "[][]");
}

#[laravel::test]
async fn text_that_isnt_a_number_stops_the_render() {
    let root = views("{{ total|baht_text }}");
    let app = configure(root.path()).create();

    let error = app
        .scope(async || {
            view("page", data! { total => "1,234.50" })
                .render()
                .unwrap_err()
                .to_string()
        })
        .await;

    assert!(
        error.contains("`baht_text` can't read `1,234.50`"),
        "{error}"
    );
}
