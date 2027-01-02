//! Small PDF files that the tests make themselves, not compressed. Original code.
#![allow(dead_code)] // each test file uses a part of it

pub mod drawn;
pub mod font;
pub mod holes;
pub mod page;
pub mod plane;
pub mod signs;
pub mod strokes;
pub mod symbol;
pub mod ways;
pub mod zero;

use pdf2sc_reader::{Drawing, Page, Refusal};

/// Objects 1 to 3 are the catalog, the pages and the content of page 1.
pub struct Sheet {
    pub content: String,
    /// What stands with the content, and with each page.
    pub content_entries: &'static str,
    pub page: &'static str,
    pub catalog: &'static str,
    pub resources: &'static str,
    /// More fonts, each a name with its object.
    pub fonts: &'static str,
    pub trailer: &'static str,
    pub box_: &'static str,
    pub pages: usize,
    /// Objects from 5 on; 4 is the font F1.
    pub more: Vec<String>,
}

impl Default for Sheet {
    fn default() -> Self {
        Self {
            content: String::new(),
            content_entries: "",
            page: "",
            catalog: "/OCProperties << /OCGs [5 0 R 6 0 R] /D << /ON [5 0 R] /OFF [6 0 R] >> >>",
            resources: "/Properties << /On 5 0 R /Off 6 0 R >>",
            fonts: "",
            trailer: "",
            box_: "0 0 600 400",
            pages: 1,
            more: vec![
                "<< /Type /OCG /Name (mm) >>".into(),
                "<< /Type /OCG /Name (inch) >>".into(),
            ],
        }
    }
}

pub fn stream(entries: &str, content: &str) -> String {
    format!(
        "<< {entries} /Length {} >>\nstream\n{content}\nendstream",
        content.len()
    )
}

impl Sheet {
    pub fn bytes(&self) -> Vec<u8> {
        let first = 5 + self.more.len();
        let kids: Vec<String> = (0..self.pages)
            .map(|i| format!("{} 0 R", first + i))
            .collect();
        let mut objects = vec![
            format!("<< /Type /Catalog /Pages 2 0 R {} >>", self.catalog),
            format!(
                "<< /Type /Pages /Kids [{}] /Count {} >>",
                kids.join(" "),
                self.pages
            ),
            stream(self.content_entries, &self.content),
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
                .into(),
        ];
        objects.extend(self.more.iter().cloned());
        let content = if self.page.contains("/Contents") {
            ""
        } else {
            "/Contents 3 0 R"
        };
        for _ in 0..self.pages {
            objects.push(format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [{}] {content} {} /Resources << /Font << /F1 4 0 R {} >> {} >> >>",
                self.box_, self.page, self.fonts, self.resources
            ));
        }
        let mut out = String::from("%PDF-1.7\n");
        let mut table = String::new();
        for (i, body) in objects.iter().enumerate() {
            table += &format!("{:010} 00000 n \n", out.len());
            out += &format!("{} 0 obj\n{body}\nendobj\n", i + 1);
        }
        let (at, size) = (out.len(), objects.len() + 1);
        out += &format!(
            "xref\n0 {size}\n0000000000 65535 f \n{table}trailer\n<< /Size {size} /Root 1 0 R {} >>\nstartxref\n{at}\n%%EOF\n",
            self.trailer
        );
        out.into_bytes()
    }

    pub fn read(&self) -> Result<Page, Refusal> {
        Drawing::open(self.bytes())?.read(0)
    }
}

/// A page with a line, so that it is a drawing, and this content.
pub fn with(content: &str) -> Sheet {
    Sheet {
        content: format!("10 10 m 200 10 l S\n{content}"),
        ..Sheet::default()
    }
}

/// `text` in Helvetica, 10 points high.
pub fn text(text: &str, x: f64, y: f64) -> String {
    format!("BT /F1 10 Tf 1 0 0 1 {x} {y} Tm ({text}) Tj ET\n")
}

/// Each text that is read, with whether it is unsure.
pub fn texts(page: &Page) -> Vec<(&str, bool)> {
    page.texts
        .iter()
        .map(|t| (t.text.as_str(), t.unsure))
        .collect()
}
