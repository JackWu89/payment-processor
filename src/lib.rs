mod error;
mod event;
mod funding;
mod processor;
mod purchase;
mod report;

use event::Event;
use processor::Processor;

pub fn process(input: &str) -> Vec<String> {
    let mut output: Vec<(usize, String)> = Vec::new();
    let mut events: Vec<(usize, event::Time, Event)> = Vec::new();

    for (index, line) in input.lines().enumerate() {
        let line_no = index + 1;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match event::parse_line(line) {
            Ok((ts, ev)) => events.push((line_no, ts, ev)),
            Err(e) => output.push((line_no, e.to_string())),
        }
    }

    events.sort_by_key(|(_, ts, _)| *ts);

    let mut processor = Processor::new();
    for (line_no, ts, ev) in &events {
        let result = match ev {
            Event::Command(command) => processor.apply(*ts, command).map(|()| None),
            Event::Query(query) => report::answer(&processor, *ts, query).map(Some),
        };
        match result {
            Ok(Some(text)) => output.push((*line_no, text)),
            Ok(None) => {}
            Err(e) => output.push((*line_no, e.to_string())),
        }
    }

    output.sort_by_key(|(line_no, _)| *line_no);
    output
        .into_iter()
        .map(|(line_no, text)| format!("{line_no}: {text}"))
        .collect()
}
