use anyhow::{anyhow, Context};
use regex::Regex;
use scraper::{ElementRef, Html, Selector};
use url::Url;

use crate::clean::{clean_multiline_text, clean_text, parse_datetime_opt};
use crate::types::TenderRecord;

pub struct ParsedPage {
    pub records: Vec<TenderRecord>,
    pub last_page: Option<u32>,
}

pub fn parse_page(html: &str) -> anyhow::Result<ParsedPage> {
    let doc = Html::parse_document(html);

    let records = parse_records(&doc)?;
    let last_page = parse_last_page(&doc);

    Ok(ParsedPage { records, last_page })
}

fn parse_records(doc: &Html) -> anyhow::Result<Vec<TenderRecord>> {
    let table_sel = Selector::parse("table.table").unwrap();
    let tr_sel = Selector::parse("tbody tr").unwrap();
    let td_sel = Selector::parse("td").unwrap();

    let table = doc
        .select(&table_sel)
        .next()
        .ok_or_else(|| anyhow!("could not find table.table"))?;

    let mut out = Vec::new();
    for tr in table.select(&tr_sel) {
        let tds: Vec<ElementRef> = tr.select(&td_sel).collect();
        if tds.len() != 8 {
            // Skip non-data rows defensively.
            continue;
        }

        let id_str = clean_text(&text_of(&tds[0]));
        let id: i64 = id_str
            .parse()
            .with_context(|| format!("invalid ID: {id_str}"))?;

        let project_name = clean_text(&text_of(&tds[1]));
        if project_name.is_empty() {
            continue;
        }

        let city = opt_text(&tds[2]);
        let publish_time = parse_datetime_opt(&text_of(&tds[3]));
        let winning_company = opt_text(&tds[4]);
        let winning_amount = opt_text(&tds[5]);

        // Preserve <br> as line breaks in contact cell.
        let contact_html = tds[6].inner_html();
        let contact_text = html_fragment_to_text_preserve_breaks(&contact_html);
        let winning_contact = {
            let s = clean_multiline_text(&contact_text);
            if s.is_empty() { None } else { Some(s) }
        };

        let inserted_time = parse_datetime_opt(&text_of(&tds[7]));

        out.push(TenderRecord {
            id,
            project_name,
            city,
            publish_time,
            winning_company,
            winning_amount,
            winning_contact,
            inserted_time,
        });
    }

    Ok(out)
}

fn parse_last_page(doc: &Html) -> Option<u32> {
    let a_sel = Selector::parse(".pagination a.page-link").ok()?;
    let mut max_page: Option<u32> = None;
    for a in doc.select(&a_sel) {
        if let Some(href) = a.value().attr("href") {
            if let Some(p) = page_from_href(href) {
                max_page = Some(max_page.map_or(p, |m| m.max(p)));
            }
        }
    }
    max_page
}

fn page_from_href(href: &str) -> Option<u32> {
    // href is like "?page=163"
    let base = Url::parse("http://example.invalid/info.php").ok()?;
    let url = base.join(href).ok()?;
    for (k, v) in url.query_pairs() {
        if k == "page" {
            return v.parse::<u32>().ok();
        }
    }
    None
}

fn text_of(el: &ElementRef) -> String {
    el.text().collect::<Vec<_>>().join("")
}

fn opt_text(el: &ElementRef) -> Option<String> {
    let s = clean_text(&text_of(el));
    if s.is_empty() { None } else { Some(s) }
}

fn html_fragment_to_text_preserve_breaks(fragment_html: &str) -> String {
    // Replace <br>, <br/>, <br /> with newlines before stripping tags.
    // This preserves contact line separation.
    static BR_RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let br_re = BR_RE.get_or_init(|| Regex::new(r"(?i)<br\s*/?>").unwrap());
    let html_with_breaks = br_re.replace_all(fragment_html, "\n");

    let frag = Html::parse_fragment(&html_with_breaks);
    frag.root_element().text().collect::<Vec<_>>().join("")
}

