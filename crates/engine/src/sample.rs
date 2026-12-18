//! Sample workbooks built in code (original content), for the start screen, demos, README
//! screenshots and tests.

use std::sync::Arc;

use gridcraft_model::{Sheet, Workbook};
use serde_json::json;

use crate::{DocState, Session};

pub const SAMPLES: &[(&str, &str)] = &[
    ("budget", "Household Budget"),
    ("sales", "Quarterly Sales Dashboard"),
    ("grades", "Gradebook"),
    ("pedago_so_diem", "Sổ điểm & Kinh phí"),
];

pub fn title(name: &str) -> String {
    SAMPLES.iter().find(|(n, _)| *n == name).map(|(_, t)| t.to_string()).unwrap_or_else(|| "Sample".into())
}

/// Builds a sample by replaying commands (so samples also exercise the command layer).
pub fn build(name: &str) -> Option<Workbook> {
    let mut s = Session::new();
    let mut wb = Workbook::new();
    if let Some(sh) = wb.sheet_mut(0) {
        sh.name = match name {
            "budget" => "Budget".into(),
            "sales" => "Sales".into(),
            "grades" => "Grades".into(),
            "pedago_so_diem" => "Sổ điểm".into(),
            _ => return None,
        };
    }
    s.add_document(DocState::new(wb, None, title(name)));
    let ok = match name {
        "budget" => budget(&mut s),
        "sales" => sales(&mut s),
        "grades" => grades(&mut s),
        "pedago_so_diem" => pedago_so_diem(&mut s),
        _ => false,
    };
    if !ok {
        return None;
    }
    let mut wb = (*s.doc().ok()?.wb).clone();
    wb.active_sheet = 0;
    if let Some(sh) = wb.sheet_mut(0) {
        sh.view_active = gridcraft_core::CellRef::default();
    }
    Some(wb)
}

fn run(s: &mut Session, id: &str, p: serde_json::Value) -> bool {
    match s.execute(id, p) {
        Ok(_) => true,
        Err(e) => {
            log::warn!("sample: {id} failed: {e}");
            false
        }
    }
}

fn sales(s: &mut Session) -> bool {
    let rows = json!([
        ["Region", "Q1", "Q2", "Q3", "Q4", "Total", "Growth", "Trend"],
        ["North", 48200, 51340, 56010, 61870],
        ["South", 39150, 37980, 42400, 45120],
        ["East", 55300, 58910, 57230, 63480],
        ["West", 61020, 64400, 70150, 76390],
        ["Central", 28740, 31260, 33980, 36510],
        ["Online", 72410, 81630, 95220, 112840],
    ]);
    let mut ok = run(s, "range.setValues", json!({"range": "B4", "values": rows}));
    ok &= run(s, "range.setValues", json!({"range": "B2", "values": [["Quarterly Sales Dashboard"]]}));
    ok &= run(s, "home.cellStyle", json!({"range": "B2", "name": "Title"}));
    ok &= run(s, "range.setValues", json!({"range": "B3", "values": [["Fiscal year 2026 · all figures in USD"]]}));
    ok &= run(s, "home.cellStyle", json!({"range": "B3", "name": "Explanatory Text"}));
    for r in 5..=10 {
        ok &= run(s, "cell.set", json!({"cell": format!("G{r}"), "input": format!("=SUM(C{r}:F{r})")}));
        ok &= run(s, "cell.set", json!({"cell": format!("H{r}"), "input": format!("=F{r}/C{r}-1")}));
        ok &= run(s, "insert.sparkline", json!({"range": format!("C{r}:F{r}"), "location": format!("I{r}"), "type": "line", "markers": true}));
    }
    ok &= run(s, "insert.table", json!({"range": "B4:I10", "style": "TableStyleMedium2", "name": "Sales"}));
    ok &= run(s, "table.totalRow", json!({"table": "Sales", "on": true}));
    for col in ["Q1", "Q2", "Q3", "Q4", "Total"] {
        ok &= run(s, "table.totalFunction", json!({"table": "Sales", "column": col, "function": "sum"}));
    }
    ok &= run(s, "table.totalFunction", json!({"table": "Sales", "column": "Growth", "function": "average"}));
    ok &= run(s, "table.totalFunction", json!({"table": "Sales", "column": "Trend", "function": "none"}));
    ok &= run(s, "home.numberFormat", json!({"range": "C5:G11", "code": "\"$\"#,##0"}));
    ok &= run(s, "home.numberFormat", json!({"range": "H5:H11", "code": "0.0%"}));
    ok &= run(s, "home.conditionalFormat", json!({"range": "G5:G10", "rule": {"type": "dataBar", "color": "#5B9BD5"}}));
    ok &= run(s, "home.conditionalFormat", json!({"range": "H5:H10", "rule": {"type": "iconSet", "set": "3Arrows"}}));
    ok &= run(s, "home.columnWidth", json!({"cols": "A:A", "width": 20}));
    ok &= run(s, "home.columnWidth", json!({"cols": "B:B", "width": 132}));
    ok &= run(s, "home.columnWidth", json!({"cols": "C:G", "width": 84}));
    ok &= run(s, "home.columnWidth", json!({"cols": "H:I", "width": 76}));
    ok &= run(s, "selection.set", json!({"range": "B4:F10"}));
    ok &= run(s, "insert.chart", json!({"type": "column", "title": "Revenue by Region", "at": "K3", "width": 460, "height": 270}));
    ok &= run(s, "selection.set", json!({"range": "B4:B10"}));
    // Pie of totals.
    ok &=
        run(s, "insert.chart", json!({"range": "B4:B10", "type": "pie", "title": "Share of Annual Total", "at": "K19", "width": 460, "height": 260}));
    if let Ok(d) = s.doc_mut() {
        let wb = Arc::make_mut(&mut d.wb);
        if let Some(sh) = wb.sheet_mut(0)
            && let Some(c) = sh.charts.last_mut()
        {
            c.series = vec![gridcraft_model::Series {
                name: Some("Sales!$G$4".into()),
                categories: Some("Sales!$B$5:$B$10".into()),
                values: "Sales!$G$5:$G$10".into(),
                bubble_sizes: None,
                color: None,
                secondary: false,
                kind: None,
                smooth: false,
                trendlines: Vec::new(),
            }];
        }
    }
    ok &= run(s, "range.setValues", json!({"range": "B14", "values": [["Best region"], ["Average quarter"], ["Online share"], ["Year-over-year"]]}));
    ok &= run(s, "cell.set", json!({"cell": "C14", "input": "=INDEX(Sales[Region],MATCH(MAX(Sales[Total]),Sales[Total],0))"}));
    ok &= run(s, "cell.set", json!({"cell": "C15", "input": "=AVERAGE(C5:F10)"}));
    ok &= run(s, "cell.set", json!({"cell": "C16", "input": "=G10/SUM(G5:G10)"}));
    ok &= run(s, "cell.set", json!({"cell": "C17", "input": "=SUM(F5:F10)/SUM(C5:C10)-1"}));
    ok &= run(s, "home.numberFormat", json!({"range": "C15", "code": "\"$\"#,##0"}));
    ok &= run(s, "home.numberFormat", json!({"range": "C16:C17", "code": "0.0%"}));
    ok &= run(s, "home.bold", json!({"range": "B14:B17", "on": true}));
    ok &= run(s, "home.borders", json!({"range": "B14:C17", "preset": "outside"}));
    ok &= run(s, "home.fillColor", json!({"range": "B14:C17", "color": "#F2F7FC"}));
    ok &= run(s, "review.newNote", json!({"cell": "H4", "text": "Q4 vs Q1 growth for each region."}));
    ok &= run(s, "selection.set", json!({"cell": "B2"}));
    ok
}

fn budget(s: &mut Session) -> bool {
    let rows = json!([
        ["Category", "Budget", "Actual", "Difference", "% Used"],
        ["Rent", 1850, 1850],
        ["Groceries", 620, 684.35],
        ["Utilities", 240, 212.8],
        ["Transport", 180, 203.5],
        ["Internet & phone", 95, 95],
        ["Insurance", 210, 210],
        ["Dining out", 200, 265.9],
        ["Entertainment", 120, 88.25],
        ["Savings", 600, 600],
        ["Art supplies", 150, 172.4],
    ]);
    let mut ok = run(s, "range.setValues", json!({"range": "B2", "values": [["Monthly Budget — October 2026"]]}));
    ok &= run(s, "home.cellStyle", json!({"range": "B2", "name": "Title"}));
    ok &= run(s, "range.setValues", json!({"range": "B4", "values": rows}));
    for r in 5..=14 {
        ok &= run(s, "cell.set", json!({"cell": format!("E{r}"), "input": format!("=C{r}-D{r}")}));
        ok &= run(s, "cell.set", json!({"cell": format!("F{r}"), "input": format!("=D{r}/C{r}")}));
    }
    ok &= run(s, "range.setValues", json!({"range": "B15", "values": [["Total"]]}));
    for c in ["C", "D", "E"] {
        ok &= run(s, "cell.set", json!({"cell": format!("{c}15"), "input": format!("=SUM({c}5:{c}14)")}));
    }
    ok &= run(s, "cell.set", json!({"cell": "F15", "input": "=D15/C15"}));
    ok &= run(s, "home.cellStyle", json!({"range": "B4:F4", "name": "Heading 3"}));
    ok &= run(s, "home.cellStyle", json!({"range": "B15:F15", "name": "Total"}));
    ok &= run(s, "home.numberFormat", json!({"range": "C5:E15", "format": "Accounting"}));
    ok &= run(s, "home.numberFormat", json!({"range": "F5:F15", "code": "0%"}));
    ok &= run(
        s,
        "home.conditionalFormat",
        json!({"range": "E5:E14", "rule": {"type": "cellIs", "operator": "less", "value": 0, "preset": "lightRedFillDarkRedText"}}),
    );
    ok &= run(s, "home.conditionalFormat", json!({"range": "F5:F14", "rule": {"type": "colorScale", "colors": ["#63BE7B", "#FFEB84", "#F8696B"]}}));
    ok &= run(s, "home.columnWidth", json!({"cols": "B:B", "width": 130}));
    ok &= run(s, "home.columnWidth", json!({"cols": "C:E", "width": 90}));
    ok &= run(s, "selection.set", json!({"range": "B4:D14"}));
    ok &= run(s, "insert.chart", json!({"type": "bar", "title": "Budget vs Actual", "at": "H3", "width": 440, "height": 300}));
    ok &= run(s, "view.freezePanes", json!({"cell": "A5"}));
    ok &= run(s, "selection.set", json!({"cell": "B2"}));
    ok
}

fn grades(s: &mut Session) -> bool {
    let rows = json!([
        ["Student", "Essay", "Midterm", "Project", "Final", "Average", "Grade"],
        ["Amara Okafor", 92, 88, 95, 91],
        ["Bruno Silva", 78, 82, 74, 80],
        ["Chen Wei", 85, 91, 89, 94],
        ["Dana Kowalski", 67, 72, 80, 70],
        ["Elif Yılmaz", 98, 95, 97, 99],
        ["Farid Haddad", 74, 69, 71, 77],
        ["Grace Mensah", 88, 84, 90, 86],
        ["Hiro Tanaka", 59, 64, 70, 62],
    ]);
    let mut ok = run(s, "range.setValues", json!({"range": "A1", "values": rows}));
    for r in 2..=9 {
        ok &= run(s, "cell.set", json!({"cell": format!("F{r}"), "input": format!("=AVERAGE(B{r}:E{r})")}));
        ok &= run(
            s,
            "cell.set",
            json!({"cell": format!("G{r}"), "input": format!("=IFS(F{r}>=90,\"A\",F{r}>=80,\"B\",F{r}>=70,\"C\",F{r}>=60,\"D\",TRUE,\"F\")")}),
        );
    }
    ok &= run(s, "home.numberFormat", json!({"range": "F2:F9", "code": "0.0"}));
    ok &= run(s, "insert.table", json!({"range": "A1:G9", "style": "TableStyleLight9", "name": "Grades"}));
    ok &= run(s, "home.columnWidth", json!({"cols": "A:A", "width": 120}));
    ok &= run(
        s,
        "home.conditionalFormat",
        json!({"range": "G2:G9", "rule": {"type": "cellIs", "operator": "equal", "value": "A", "preset": "greenFillDarkGreenText"}}),
    );
    ok &= run(s, "home.conditionalFormat", json!({"range": "F2:F9", "rule": {"type": "dataBar", "color": "#63BE7B"}}));
    ok
}

fn pedago_so_diem(s: &mut Session) -> bool {
    let mut ok = run(s, "pageLayout.theme", json!({"name": "Pedago Học vụ"}));
    ok &= run(s, "range.setValues", json!({"range": "B2", "values": [["SỔ THEO DÕI ĐIỂM & XẾP LOẠI LỚP 10A1"]]}));
    ok &= run(s, "home.cellStyle", json!({"range": "B2", "name": "Title"}));
    ok &= run(s, "range.setValues", json!({"range": "B3", "values": [["Học kỳ I · Năm học 2026–2027"]]}));
    ok &= run(s, "home.cellStyle", json!({"range": "B3", "name": "Explanatory Text"}));

    let students = json!([
        ["Họ và tên", "Thường xuyên", "Giữa kỳ", "Cuối kỳ", "Điểm TB", "Xếp loại", "Học bổng"],
        ["Nguyễn Minh Anh", 9.2, 8.8, 9.4],
        ["Trần Hoàng Nam", 8.0, 8.2, 8.5],
        ["Lê Thị Thu Hà", 7.5, 7.0, 7.8],
        ["Phạm Đức Huy", 8.8, 8.6, 9.0],
        ["Hoàng Khánh Linh", 6.5, 6.0, 6.2],
        ["Vũ Quang Minh", 7.0, 7.4, 7.6],
        ["Đỗ Ngọc Ánh", 8.2, 8.0, 8.4],
        ["Bùi Tuấn Kiệt", 4.8, 4.5, 4.6],
    ]);
    ok &= run(s, "range.setValues", json!({"range": "B4", "values": students}));
    for r in 5..=12 {
        ok &= run(s, "cell.set", json!({"cell": format!("F{r}"), "input": format!("=ROUND((C{r}+D{r}*2+E{r}*3)/6,1)")}));
        ok &= run(
            s,
            "cell.set",
            json!({"cell": format!("G{r}"), "input": format!("=IF(F{r}>=8,\"Giỏi\",IF(F{r}>=6.5,\"Khá\",IF(F{r}>=5,\"Đạt\",\"Chưa đạt\")))")}),
        );
        ok &= run(s, "cell.set", json!({"cell": format!("H{r}"), "input": format!("=IF(F{r}>=8.5,1500000,IF(F{r}>=8,800000,0))")}));
    }
    ok &= run(s, "insert.table", json!({"range": "B4:H12", "style": "TableStyleMedium2", "name": "SoDiem"}));
    ok &= run(s, "home.numberFormat", json!({"range": "C5:F12", "code": "0.0"}));
    ok &= run(s, "home.numberFormat", json!({"range": "H5:H12", "code": "#,##0 \"₫\""}));

    // Summary table: Kinh phí học liệu (B15:E20)
    ok &= run(s, "range.setValues", json!({"range": "B14", "values": [["Kinh phí học liệu"]]}));
    ok &= run(s, "home.cellStyle", json!({"range": "B14", "name": "Heading 2"}));
    let expenses = json!([
        ["Hạng mục kinh phí", "Dự toán", "Thực chi", "Tỷ lệ sử dụng"],
        ["Học bổng khuyến khích", 5000000],
        ["In ấn đề kiểm tra & phiếu học tập", 1800000, 1650000],
        ["Sách tham khảo & học liệu số", 2400000, 2150000],
        ["Thiết bị dạy học & đồ dùng lớp", 1500000, 1420000],
        ["Tổng cộng"],
    ]);
    ok &= run(s, "range.setValues", json!({"range": "B15", "values": expenses}));
    ok &= run(s, "cell.set", json!({"cell": "D16", "input": "=SUM(H5:H12)"}));
    for r in 16..=19 {
        ok &= run(s, "cell.set", json!({"cell": format!("E{r}"), "input": format!("=D{r}/C{r}")}));
    }
    ok &= run(s, "cell.set", json!({"cell": "C20", "input": "=SUM(C16:C19)"}));
    ok &= run(s, "cell.set", json!({"cell": "D20", "input": "=SUM(D16:D19)"}));
    ok &= run(s, "cell.set", json!({"cell": "E20", "input": "=D20/C20"}));
    ok &= run(s, "home.cellStyle", json!({"range": "B15:E15", "name": "Heading 3"}));
    ok &= run(s, "home.cellStyle", json!({"range": "B20:E20", "name": "Total"}));
    ok &= run(s, "home.numberFormat", json!({"range": "C16:D20", "code": "#,##0 \"₫\""}));
    ok &= run(s, "home.numberFormat", json!({"range": "E16:E20", "code": "0.0%"}));
    ok &= run(s, "home.borders", json!({"range": "B15:E20", "preset": "outside"}));

    // Conditional formatting
    ok &= run(s, "home.conditionalFormat", json!({"range": "F5:F12", "rule": {"type": "dataBar", "color": "#1F4E8C"}}));
    ok &= run(
        s,
        "home.conditionalFormat",
        json!({"range": "G5:G12", "rule": {"type": "cellIs", "operator": "equal", "value": "Giỏi", "preset": "greenFillDarkGreenText"}}),
    );
    ok &= run(
        s,
        "home.conditionalFormat",
        json!({"range": "G5:G12", "rule": {"type": "cellIs", "operator": "equal", "value": "Chưa đạt", "preset": "lightRedFillDarkRedText"}}),
    );

    // Column widths
    ok &= run(s, "home.columnWidth", json!({"cols": "A:A", "width": 20}));
    ok &= run(s, "home.columnWidth", json!({"cols": "B:B", "width": 210}));
    ok &= run(s, "home.columnWidth", json!({"cols": "C:E", "width": 116}));
    ok &= run(s, "home.columnWidth", json!({"cols": "F:G", "width": 96}));
    ok &= run(s, "home.columnWidth", json!({"cols": "H:H", "width": 120}));

    // Column chart at J3 comparing Điểm TB
    ok &= run(
        s,
        "insert.chart",
        json!({"range": "B4:F12", "type": "column", "title": "Điểm TB học sinh lớp 10A1", "at": "J3", "width": 460, "height": 300}),
    );
    if let Ok(d) = s.doc_mut() {
        let wb = Arc::make_mut(&mut d.wb);
        if let Some(sh) = wb.sheet_mut(0) {
            let sh_ref = gridcraft_formula::quote_sheet(&sh.name);
            if let Some(c) = sh.charts.last_mut() {
                c.series = vec![gridcraft_model::Series {
                    name: Some(format!("{sh_ref}!$F$4")),
                    categories: Some(format!("{sh_ref}!$B$5:$B$12")),
                    values: format!("{sh_ref}!$F$5:$F$12"),
                    bubble_sizes: None,
                    color: None,
                    secondary: false,
                    kind: None,
                    smooth: false,
                    trendlines: Vec::new(),
                }];
            }
        }
    }

    ok &= run(s, "selection.set", json!({"cell": "B2"}));
    ok
}

/// A blank sheet (for callers that need one without a session).
pub fn blank_sheet(name: &str) -> Sheet {
    Sheet::new(name)
}
