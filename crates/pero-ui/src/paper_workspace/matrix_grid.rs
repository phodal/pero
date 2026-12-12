//! Reading matrix: papers down the side, comparison fields across.
use super::model::MatrixCell;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReadingMatrix {
    pub columns: Vec<String>,
    pub papers: Vec<String>,
    pub slots: Vec<Vec<Vec<usize>>>,
}

pub(crate) fn reading_matrix(cells: &[MatrixCell]) -> ReadingMatrix {
    let mut columns = Vec::new();
    let mut papers = Vec::new();
    for cell in cells {
        if !columns.iter().any(|column| column == &cell.column) {
            columns.push(cell.column.clone());
        }
        if !papers.iter().any(|paper| paper == &cell.paper_id) {
            papers.push(cell.paper_id.clone());
        }
    }
    let slots = papers
        .iter()
        .map(|paper| {
            columns
                .iter()
                .map(|column| {
                    cells
                        .iter()
                        .enumerate()
                        .filter_map(|(index, cell)| (cell.paper_id == *paper && cell.column == *column).then_some(index))
                        .collect()
                })
                .collect()
        })
        .collect();
    ReadingMatrix { columns, papers, slots }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(column: &str, paper: &str, page: u32, kind: &str, quote: &str) -> MatrixCell {
        MatrixCell {
            id: "aa".repeat(32),
            column: column.into(),
            paper_id: paper.into(),
            page,
            kind: kind.into(),
            quote: quote.into(),
            note: String::new(),
            annotation_id: String::new(),
        }
    }

    #[test]
    fn reading_matrix_keeps_first_seen_columns_and_stacks_a_cell() {
        let cells = vec![
            cell("Evidence", "p1", 2, "highlight", "Exact"),
            cell("Figure", "p1", 3, "figure", ""),
            cell("Evidence", "p2", 1, "highlight", "Other"),
            cell("Evidence", "p1", 4, "highlight", "Second"),
        ];
        let grid = reading_matrix(&cells);
        assert_eq!(grid.columns, vec!["Evidence".to_string(), "Figure".to_string()]);
        assert_eq!(grid.papers, vec!["p1".to_string(), "p2".to_string()]);
        assert_eq!(grid.slots[0][0], vec![0, 3]);
        assert_eq!(grid.slots[0][1], vec![1]);
        assert_eq!(grid.slots[1][0], vec![2]);
        assert_eq!(grid.slots[1][1], Vec::<usize>::new());
        assert!(reading_matrix(&[]).columns.is_empty());
    }
}
