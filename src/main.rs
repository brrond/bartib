use anyhow::{bail, Context, Result};
use bartib::args::get_matches;
use bartib::conf::{get_default_config, Config};
use chrono::{Datelike, Duration, Local, NaiveDate, NaiveTime};
use clap::{App, ArgMatches};

use bartib::data::getter::ActivityFilter;
use bartib::data::processor;

#[cfg(windows)]
use nu_ansi_term::enable_ansi_support;

fn main() -> Result<()> {
    #[cfg(windows)]
    if let Err(e) = enable_ansi_support() {
        println!("Could not enable ansi support! Errorcode: {}", e);
    }

    let default_config_path = get_default_config();
    let matches = get_matches(App::new("bartib"), &default_config_path);

    let config_name = matches
        .value_of("config")
        .context("Config file must be provided")?;
    let config_object = config::Config::builder()
        .add_source(config::File::with_name(config_name))
        .build()
        .context("Can't determine config")?;
    let config: Config = config_object
        .try_deserialize::<Config>()
        .context("Can't read the config")?;

    run_subcommand(&matches, config)
}

fn run_subcommand(matches: &ArgMatches, config: Config) -> Result<()> {
    match matches.subcommand() {
        ("start", Some(sub_m)) => {
            let project_name = sub_m.value_of("project").unwrap_or("Unknown project");
            let activity_description = sub_m.value_of("description").unwrap_or("No description");
            let time = get_time_argument_or_ignore(sub_m.value_of("time"), "-t/--time")
                .map(|t| Local::now().date_naive().and_time(t));

            bartib::controller::manipulation::start(
                &config.file,
                project_name,
                activity_description,
                time,
            )
        }
        ("change", Some(sub_m)) => {
            let project_name = sub_m.value_of("project");
            let activity_description = sub_m.value_of("description");
            let time = get_time_argument_or_ignore(sub_m.value_of("time"), "-t/--time")
                .map(|t| Local::now().date_naive().and_time(t));

            bartib::controller::manipulation::change(
                &config.file,
                project_name,
                activity_description,
                time,
            )
        }
        ("continue", Some(sub_m)) => {
            let project_name = sub_m.value_of("project");
            let activity_description = sub_m.value_of("description");
            let time = get_time_argument_or_ignore(sub_m.value_of("time"), "-t/--time")
                .map(|t| Local::now().date_naive().and_time(t));
            let number =
                get_number_argument_or_ignore(sub_m.value_of("number"), "-n/--number").unwrap_or(0);

            bartib::controller::manipulation::continue_last_activity(
                &config.file,
                project_name,
                activity_description,
                time,
                number,
            )
        }
        ("stop", Some(sub_m)) => {
            let time = get_time_argument_or_ignore(sub_m.value_of("time"), "-t/--time")
                .map(|t| Local::now().date_naive().and_time(t));

            bartib::controller::manipulation::stop(&config.file, time)
        }
        ("cancel", Some(_)) => bartib::controller::manipulation::cancel(&config.file),
        ("list", Some(sub_m)) => {
            let filter = create_filter_for_arguments(sub_m);
            let processors = create_processors_for_arguments(sub_m);
            let do_group_activities = !sub_m.is_present("no_grouping") && filter.date.is_none();
            bartib::controller::list::list(&config.file, filter, do_group_activities, processors)
        }
        ("report", Some(sub_m)) => {
            let filter = create_filter_for_arguments(sub_m);
            let processors = create_processors_for_arguments(sub_m);
            bartib::controller::report::show_report(&config.file, filter, processors)
        }
        ("projects", Some(sub_m)) => bartib::controller::list::list_projects(
            &config.file,
            sub_m.is_present("current"),
            sub_m.is_present("no-quotes"),
        ),
        ("last", Some(sub_m)) => {
            let number = get_number_argument_or_ignore(sub_m.value_of("number"), "-n/--number")
                .unwrap_or(10);
            bartib::controller::list::list_last_activities(&config.file, number)
        }
        ("edit", Some(sub_m)) => {
            let optional_editor_command = sub_m.value_of("editor");
            bartib::controller::manipulation::start_editor(&config.file, optional_editor_command)
        }
        ("check", Some(_)) => bartib::controller::list::check(&config.file),
        ("search", Some(sub_m)) => {
            let search_term = sub_m.value_of("search_term");
            bartib::controller::list::search(&config.file, search_term)
        }
        ("commit", Some(sub_m)) => {
            let project_name = sub_m.value_of("project").unwrap();
            let activity_description = sub_m.value_of("description").unwrap();

            bartib::controller::manipulation::commit(
                &config.file,
                project_name,
                activity_description,
            )
        }
        ("push", Some(sub_m)) => {
            let filter = create_filter_for_arguments(sub_m);
            let processors = create_processors_for_arguments(sub_m);

            let jira_server = sub_m.value_of("jira_server");
            let jira_user = sub_m.value_of("jira_user");
            let jira_token = sub_m.value_of("jira_token");

            bartib::controller::push::jira(
                &config.file,
                filter,
                processors,
                jira_server.unwrap(),
                jira_user.unwrap(),
                jira_token.unwrap(),
            )
        }
        _ => bail!("Unknown command"),
    }
}

fn create_processors_for_arguments(sub_m: &ArgMatches) -> processor::ProcessorList {
    let mut processors: Vec<Box<dyn processor::ActivityProcessor>> = Vec::new();

    if let Some(round) = get_duration_argument_or_ignore(sub_m.value_of("round"), "--round") {
        processors.push(Box::new(processor::RoundProcessor { round }));
    }

    processors
}

fn create_filter_for_arguments<'a>(sub_m: &'a ArgMatches) -> ActivityFilter<'a> {
    let mut filter = ActivityFilter {
        number_of_activities: get_number_argument_or_ignore(
            sub_m.value_of("number"),
            "-n/--number",
        ),
        from_date: get_date_argument_or_ignore(sub_m.value_of("from_date"), "--from"),
        to_date: get_date_argument_or_ignore(sub_m.value_of("to_date"), "--to"),
        date: get_date_argument_or_ignore(sub_m.value_of("date"), "-d/--date"),
        project: sub_m.value_of("project"),
    };

    let today = Local::now().naive_local().date();
    if sub_m.is_present("yesterday") {
        filter.date = Some(today - Duration::days(1));
    }

    if sub_m.is_present("current_week") {
        filter.from_date =
            Some(today - Duration::days(i64::from(today.weekday().num_days_from_monday())));
        filter.to_date = Some(
            today - Duration::days(i64::from(today.weekday().num_days_from_monday()))
                + Duration::days(6),
        );
    }

    if sub_m.is_present("last_week") {
        filter.from_date = Some(
            today
                - Duration::days(i64::from(today.weekday().num_days_from_monday()))
                - Duration::weeks(1),
        );
        filter.to_date = Some(
            today
                - Duration::days(i64::from(today.weekday().num_days_from_monday()))
                - Duration::weeks(1)
                + Duration::days(6),
        )
    }

    // Default is today.
    if !sub_m.is_present("all") && filter.from_date.is_none() && filter.date.is_none() {
        filter.date = Some(today);
    }

    filter
}

fn get_number_argument_or_ignore(
    number_argument: Option<&str>,
    argument_name: &str,
) -> Option<usize> {
    if let Some(number_string) = number_argument {
        let parsing_result = number_string.parse();

        if let Ok(number) = parsing_result {
            Some(number)
        } else {
            println!(
                "Can not parse \"{number_string}\" as number. Argument for {argument_name} is ignored"
            );
            None
        }
    } else {
        None
    }
}

fn get_date_argument_or_ignore(
    date_argument: Option<&str>,
    argument_name: &str,
) -> Option<NaiveDate> {
    if let Some(date_string) = date_argument {
        let parsing_result = NaiveDate::parse_from_str(date_string, bartib::conf::FORMAT_DATE);

        match parsing_result {
            Ok(date) => Some(date),
            Err(parsing_error) => {
                println!(
                    "Can not parse \"{date_string}\" as date. Argument for {argument_name} is ignored ({parsing_error})"
                );
                None
            }
        }
    } else {
        None
    }
}

fn get_time_argument_or_ignore(
    time_argument: Option<&str>,
    argument_name: &str,
) -> Option<NaiveTime> {
    if let Some(time_string) = time_argument {
        let parsing_result = NaiveTime::parse_from_str(time_string, bartib::conf::FORMAT_TIME);

        match parsing_result {
            Ok(date) => Some(date),
            Err(parsing_error) => {
                println!(
                    "Can not parse \"{time_string}\" as time. Argument for {argument_name} is ignored ({parsing_error})"
                );
                None
            }
        }
    } else {
        None
    }
}

fn get_duration_argument_or_ignore(
    duration_argument: Option<&str>,
    argument_name: &str,
) -> Option<chrono::Duration> {
    if let Some(duration_string) = duration_argument {
        // extract last character, leave the rest as number
        let (number_string, duration_unit) = duration_string.split_at(duration_string.len() - 1);

        let number: Option<i64> = number_string.parse().ok();

        match number {
            Some(number) => match duration_unit {
                "m" => Some(chrono::Duration::minutes(number)),
                "h" => Some(chrono::Duration::hours(number)),
                _ => {
                    println!(
                            "Can not parse \"{duration_string}\" as duration. Argument for {argument_name} is ignored"
                        );
                    None
                }
            },
            None => None,
        }
    } else {
        None
    }
}
