mod common;

use common::{ScheduleItemBuilder, load_fixture, network_show_details, web_show_details};
use whatsonrustytv::api::transform::{transform_schedule, transform_schedule_item};
use whatsonrustytv::api::tvmaze::ScheduleItem;

#[test]
fn test_transform_network_schedule_fixture() {
  let json = load_fixture("network_schedule.json");
  let items: Vec<ScheduleItem> = serde_json::from_str(&json).unwrap();
  let shows = transform_schedule(&items);

  assert_eq!(shows.len(), 3);
  assert_eq!(shows[0].name, "60 Minutes");
  assert_eq!(shows[0].network, "CBS (US)");
  assert_eq!(shows[0].airtime, Some("19:00".to_string()));

  assert_eq!(shows[1].name, "Industry");
  assert_eq!(shows[1].network, "HBO (US)");
  assert_eq!(shows[1].season, 4);
  assert_eq!(shows[1].number, 7);

  assert_eq!(shows[2].name, "The Voice");
  assert_eq!(shows[2].show_type, "Reality");
}

#[test]
fn test_transform_web_schedule_fixture() {
  let json = load_fixture("web_schedule.json");
  let items: Vec<ScheduleItem> = serde_json::from_str(&json).unwrap();
  let shows = transform_schedule(&items);

  assert_eq!(shows.len(), 3);
  assert_eq!(shows[0].name, "Stream Show");
  assert_eq!(shows[0].network, "Netflix");
  assert_eq!(shows[0].airtime, None); // empty string filtered
  assert_eq!(shows[0].season, 1);
  assert_eq!(shows[0].number, 1);
  assert_eq!(shows[2].number, 3);
}

#[test]
fn test_transform_network_show_via_builder() {
  let details = network_show_details(44778, "Industry", "Scripted", "HBO", "US");
  let item = ScheduleItemBuilder::new()
    .id(1)
    .airtime("21:00")
    .season(4)
    .number(7)
    .show_details(details)
    .build();

  let show = transform_schedule_item(&item).unwrap();
  assert_eq!(show.id, 44778);
  assert_eq!(show.name, "Industry");
  assert_eq!(show.network, "HBO (US)");
  assert_eq!(show.season, 4);
  assert_eq!(show.number, 7);
}

#[test]
fn test_transform_web_show_via_builder() {
  let details = web_show_details(55001, "Stranger Things", "Netflix");
  let item = ScheduleItemBuilder::new()
    .id(2)
    .no_airtime()
    .season(5)
    .number(1)
    .embedded_show(details)
    .build();

  let show = transform_schedule_item(&item).unwrap();
  assert_eq!(show.name, "Stranger Things");
  assert_eq!(show.network, "Netflix");
  assert_eq!(show.airtime, None);
}

#[test]
fn test_transform_mixed_batch_with_invalid() {
  let valid = ScheduleItemBuilder::new()
    .id(1)
    .show_details(network_show_details(
      100,
      "Good Show",
      "Scripted",
      "HBO",
      "US",
    ))
    .build();
  let invalid = ScheduleItemBuilder::new().id(2).no_show().build();
  let valid2 = ScheduleItemBuilder::new()
    .id(3)
    .embedded_show(web_show_details(200, "Stream Show", "Netflix"))
    .build();

  let shows = transform_schedule(&[valid, invalid, valid2]);
  assert_eq!(shows.len(), 2);
  assert_eq!(shows[0].name, "Good Show");
  assert_eq!(shows[1].name, "Stream Show");
}

#[test]
fn test_transform_empty_input() {
  let shows = transform_schedule(&[]);
  assert!(shows.is_empty());
}
