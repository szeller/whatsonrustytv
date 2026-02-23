mod common;

use common::{ShowBuilder, default_show_options};
use whatsonrustytv::filters::apply_filters;

#[test]
fn test_deduplication_removes_duplicates() {
  let shows = vec![
    ShowBuilder::new()
      .id(1)
      .name("Show A")
      .network("HBO (US)")
      .season(1)
      .number(1)
      .build(),
    ShowBuilder::new()
      .id(1)
      .name("Show A")
      .network("HBO (US)")
      .season(1)
      .number(1)
      .build(),
  ];

  let mut options = default_show_options();
  options.networks = vec!["HBO".to_string()];
  options.min_airtime = None;

  let result = apply_filters(shows, &options);
  assert_eq!(result.len(), 1);
}

#[test]
fn test_type_filtering() {
  let shows = vec![
    ShowBuilder::new()
      .id(1)
      .name("Scripted Show")
      .show_type("Scripted")
      .network("HBO (US)")
      .build(),
    ShowBuilder::new()
      .id(2)
      .name("Talk Show")
      .show_type("Talk Show")
      .network("HBO (US)")
      .build(),
    ShowBuilder::new()
      .id(3)
      .name("Reality Show")
      .show_type("Reality")
      .network("HBO (US)")
      .build(),
  ];

  let mut options = default_show_options();
  options.types = vec!["Scripted".to_string()];
  options.networks = vec!["HBO".to_string()];
  options.min_airtime = None;

  let result = apply_filters(shows, &options);
  assert_eq!(result.len(), 1);
  assert_eq!(result[0].name, "Scripted Show");
}

#[test]
fn test_network_filtering_strips_country_code() {
  let shows = vec![
    ShowBuilder::new()
      .id(1)
      .name("HBO Show")
      .network("HBO (US)")
      .build(),
    ShowBuilder::new()
      .id(2)
      .name("BBC Show")
      .network("BBC One (GB)")
      .build(),
  ];

  let mut options = default_show_options();
  options.networks = vec!["HBO".to_string()];
  options.types = vec!["Scripted".to_string()];
  options.min_airtime = None;

  let result = apply_filters(shows, &options);
  assert_eq!(result.len(), 1);
  assert_eq!(result[0].name, "HBO Show");
}

#[test]
fn test_multiple_filters_compose() {
  let shows = vec![
    ShowBuilder::new()
      .id(1)
      .name("Good Show")
      .show_type("Scripted")
      .language("English")
      .network("HBO (US)")
      .airtime("21:00")
      .build(),
    ShowBuilder::new()
      .id(2)
      .name("Wrong Type")
      .show_type("Talk Show")
      .language("English")
      .network("HBO (US)")
      .airtime("21:00")
      .build(),
    ShowBuilder::new()
      .id(3)
      .name("Wrong Network")
      .show_type("Scripted")
      .language("English")
      .network("CBS (US)")
      .airtime("21:00")
      .build(),
    ShowBuilder::new()
      .id(4)
      .name("Wrong Language")
      .show_type("Scripted")
      .language("Spanish")
      .network("HBO (US)")
      .airtime("21:00")
      .build(),
  ];

  let options = default_show_options();
  let result = apply_filters(shows, &options);
  assert_eq!(result.len(), 1);
  assert_eq!(result[0].name, "Good Show");
}

#[test]
fn test_empty_input_produces_empty_output() {
  let options = default_show_options();
  let result = apply_filters(vec![], &options);
  assert!(result.is_empty());
}

#[test]
fn test_name_exclusion_filter() {
  let shows = vec![
    ShowBuilder::new()
      .id(1)
      .name("Keep This")
      .network("HBO (US)")
      .build(),
    ShowBuilder::new()
      .id(2)
      .name("Exclude This")
      .network("HBO (US)")
      .build(),
  ];

  let mut options = default_show_options();
  options.networks = vec!["HBO".to_string()];
  options.min_airtime = None;
  options.exclude_show_names = vec!["Exclude".to_string()];

  let result = apply_filters(shows, &options);
  assert_eq!(result.len(), 1);
  assert_eq!(result[0].name, "Keep This");
}
