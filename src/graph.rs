use rand::RngExt;
use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::Path;

#[derive(Default, Debug, Clone, Copy)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub weight: f32,
    pub capacity: f32,
    pub flow: f32,
    pub is_directed: bool,
}
#[derive(Default, Debug, Clone)]
pub struct Node {
    pub id: i32,
    pub neighbors: Vec<i32>,
}

#[derive(Default, Debug, Clone)]
pub struct Graph{
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub visited_index: Vec<usize>,
    pub stack: Vec<usize>,
    pub queue: VecDeque<usize>,
}
impl Graph {
    //БЛОК 1 сохранение, загрузка
    pub fn save_to_csv<P: AsRef<Path>>(&self, path: P) -> std::io::Result<()> {
        let n = self.nodes.len();
        let mut grid = vec![vec![None::<(f32, f32, f32)>; n]; n];

        for edge in &self.edges {
            if edge.from < n && edge.to < n {
                grid[edge.from][edge.to] = Some((edge.weight, edge.capacity, edge.flow));
                if !edge.is_directed {
                    grid[edge.to][edge.from] = Some((edge.weight, edge.capacity, edge.flow));
                }
            }
        }

        let file = File::create(path)?;
        let mut writer = BufWriter::new(file);

        // Заголовок с ID вершин: ,id0,id1,...
        let mut header = Vec::with_capacity(n + 1);
        header.push(String::new());
        for node in &self.nodes {
            header.push(node.id.to_string());
        }
        writeln!(writer, "{}", header.join(","))?;

        for (i, row) in grid.into_iter().enumerate() {
            let mut cells = Vec::with_capacity(n + 1);
            cells.push(self.nodes[i].id.to_string());
            for cell in row {
                let formatted = match cell {
                    Some((_, cap, flow)) if flow != 0.0 => format!("{}/{}", cap, flow),
                    Some((_, cap, _)) if cap > 0.0 => format!("{}", cap),
                    Some((weight, _, _)) => format!("{}", weight),
                    None => "0".to_string(),
                };
                cells.push(formatted);
            }
            writeln!(writer, "{}", cells.join(","))?;
        }

        writer.flush()?;
        Ok(())
    }
    pub fn load_from_csv<P: AsRef<Path>>(&mut self, path: P, is_directed: bool) -> Result<(), String> {
        let file = File::open(path).map_err(|e| format!("Ошибка открытия файла: {}", e))?;
        let reader = BufReader::new(file);

        let mut raw_rows: Vec<Vec<String>> = Vec::new();

        for (line_idx, line_res) in reader.lines().enumerate() {
            let line = line_res.map_err(|e| format!("Ошибка чтения строки {}: {}", line_idx + 1, e))?;
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }

            let sep = if trimmed.contains(';') { ';' } else { ',' };
            let row: Vec<String> = trimmed.split(sep).map(|c| c.trim().to_string()).collect();
            raw_rows.push(row);
        }

        let total_rows = raw_rows.len();
        if total_rows == 0 {
            return Err("CSV файл пуст".to_string());
        }

        for (i, row) in raw_rows.iter().enumerate() {
            if row.len() != total_rows {
                return Err(format!(
                    "Матрица не квадратная: строка {} имеет {} элементов вместо {}",
                    i + 1,
                    row.len(),
                    total_rows
                ));
            }
        }

        // Поддержка обоих форматов:
        // 1) С заголовками вершин (первая ячейка пустая: ,id0,id1,...)
        // 2) Чистая матрица смежности NxN (например, transp.csv / matrix1.csv)
        let has_headers = total_rows > 1 && raw_rows[0][0].is_empty();
        let offset = if has_headers { 1 } else { 0 };
        let n = total_rows - offset;
        if n == 0 {
            return Err("CSV файл не содержит данных матрицы".to_string());
        }

        let mut node_ids = Vec::with_capacity(n);
        if has_headers {
            for i in 0..n {
                let header_label = &raw_rows[0][i + 1];
                let parsed_id = header_label.parse::<i32>().unwrap_or(i as i32);
                let unique_id = if node_ids.contains(&parsed_id) {
                    i as i32
                } else {
                    parsed_id
                };
                node_ids.push(unique_id);
            }
        } else {
            for i in 0..n {
                node_ids.push(i as i32);
            }
        }

        let mut matrix: Vec<Vec<(f32, f32)>> = Vec::with_capacity(n);
        for i in 0..n {
            let mut row = Vec::with_capacity(n);
            for j in 0..n {
                let cell = &raw_rows[i + offset][j + offset];
                let parsed = Self::parse_cell(cell).map_err(|e| {
                    format!(
                        "Строка {}, столбец {}: {}",
                        i + offset + 1,
                        j + offset + 1,
                        e
                    )
                })?;
                row.push(parsed);
            }
            matrix.push(row);
        }

        self.nodes.clear();
        self.edges.clear();
        self.visited_index.clear();
        self.stack.clear();
        self.queue.clear();

        for id in node_ids {
            self.nodes.push(Node {
                id,
                neighbors: Vec::new(),
            });
        }

        for i in 0..n {
            for j in 0..n {
                let (capacity, flow) = matrix[i][j];
                if capacity > 0.0 || flow != 0.0 {
                    if !is_directed && j < i {
                        continue;
                    }

                    self.edges.push(Edge {
                        from: i,
                        to: j,
                        weight: capacity,
                        capacity,
                        flow,
                        is_directed,
                    });

                    let to_id = self.nodes[j].id;
                    if !self.nodes[i].neighbors.contains(&to_id) {
                        self.nodes[i].neighbors.push(to_id);
                    }

                    if !is_directed {
                        let from_id = self.nodes[i].id;
                        if !self.nodes[j].neighbors.contains(&from_id) {
                            self.nodes[j].neighbors.push(from_id);
                        }
                    }
                }
            }
        }

        Ok(())
    }
    fn parse_cell(cell: &str) -> Result<(f32, f32), String> {
        if cell.is_empty() || cell == "0" {
            return Ok((0.0, 0.0));
        }

        if let Some((cap_str, flow_str)) = cell.split_once('/') {
            let capacity: f32 = cap_str
                .trim()
                .parse()
                .map_err(|_| format!("некорректная пропускная способность '{}'", cap_str.trim()))?;
            let flow: f32 = flow_str
                .trim()
                .parse()
                .map_err(|_| format!("некорректный поток '{}'", flow_str.trim()))?;
            Ok((capacity, flow))
        } else {
            let capacity: f32 = cell
                .parse()
                .map_err(|_| format!("некорректное число '{}'", cell))?;
            Ok((capacity, 0.0))
        }
    }

    //БЛОК 2 методы ребер
    pub fn add_edge(&mut self, from: usize, to: usize) -> Result<(), ()> {
        // Запрет на петли
        if from == to {
            return Err(());
        }
        // Проверяем, что оба индекса существуют в векторе `self.nodes`
        if let (Some(_), Some(_)) = (self.nodes.get(from), self.nodes.get(to)) {
            // Проверка на дубликат ребра
            let exists = self.edges.iter().any(|e| {
                (e.from == from && e.to == to)
                    || (!e.is_directed && e.from == to && e.to == from)
            });

            if exists {
                return Err(());
            }

            let is_directed = true;
            self.edges.push(Edge {
                from,
                to,
                weight: 1.0,
                capacity: 0.0,
                flow: 0.0,
                is_directed,
            });

            let to_id = self.nodes[to].id;
            if !self.nodes[from].neighbors.contains(&to_id) {
                self.nodes[from].neighbors.push(to_id);
            }
            if !is_directed {
                let from_id = self.nodes[from].id;
                if !self.nodes[to].neighbors.contains(&from_id) {
                    self.nodes[to].neighbors.push(from_id);
                }
            }
            Ok(())
        } else {
            // Хотя бы один из индексов выходит за границы `self.nodes`
            Err(())
        }
    }

    pub fn remove_edge(&mut self, edge_index: usize) -> Option<Edge> {
        if edge_index >= self.edges.len() {
            return None;
        }
        let removed = self.edges.remove(edge_index);
        if removed.from < self.nodes.len() && removed.to < self.nodes.len() {
            let from_id = self.nodes[removed.from].id;
            let to_id = self.nodes[removed.to].id;

            let still_has_forward = self.edges.iter().any(|e| {
                (e.from == removed.from && e.to == removed.to)
                    || (!e.is_directed && e.from == removed.to && e.to == removed.from)
            });
            if !still_has_forward {
                self.nodes[removed.from].neighbors.retain(|&id| id != to_id);
            }

            if !removed.is_directed {
                let still_has_back = self.edges.iter().any(|e| {
                    (e.from == removed.to && e.to == removed.from)
                        || (!e.is_directed && e.from == removed.from && e.to == removed.to)
                });
                if !still_has_back {
                    self.nodes[removed.to].neighbors.retain(|&id| id != from_id);
                }
            }
        }
        Some(removed)
    }

    //Блок 3 методы вершин
    pub fn find_node(&mut self, id: i32)->Option<usize>{//Возвращяет индекс в списке
        for (index,node) in self.nodes.iter().enumerate() {
            if node.id == id{
                return Some(index);
            }
        }
        None
    }
    pub fn change_node_by_index_wh_id(&mut self, index: usize, id: i32) -> Result<(), String> {
        if index >= self.nodes.len() {
            return Err(format!("Индекс {index} вне диапазона"));
        }
        if self.nodes.iter().any(|node| node.id == id) {
            return Err(format!("Id {id} занят"));
        }

        let old_id = self.nodes[index].id;
        self.nodes[index].id = id;
        for node in &mut self.nodes {
            for neighbor in &mut node.neighbors {
                if *neighbor == old_id {
                    *neighbor = id;
                }
            }
        }
        Ok(())
    }
    pub fn change_node_by_index(&mut self, index: usize) {
        if index >= self.nodes.len() {
            return;
        }

        let id = self.generate_id();// генерим id
        let old_id = self.nodes[index].id;
        self.nodes[index].id = id;
        for node in &mut self.nodes {
            for neighbor in &mut node.neighbors {
                if *neighbor == old_id {
                    *neighbor = id;
                }
            }
        }
    }
    pub fn del_node_by_index(&mut self, index: usize) -> Result<i32, String> {
        if index >= self.nodes.len() {
            return Err(format!("Индекс {index} вне диапазона"));
        }

        let removed_id = self.nodes.remove(index).id;
        for node in self.nodes.iter_mut() {
            node.neighbors.retain(|&x| x != removed_id);
        }

        // Удаляем инцидентные рёбра и пересчитываем индексы вершин > index
        self.edges.retain(|e| e.from != index && e.to != index);
        for edge in &mut self.edges {
            if edge.from > index {
                edge.from -= 1;
            }
            if edge.to > index {
                edge.to -= 1;
            }
        }

        self.visited_index.clear();
        self.stack.clear();
        self.queue.clear();

        Ok(removed_id)
    }
    pub fn del_node_by_id(&mut self, id: i32) -> Option<usize> {
        let index = self.nodes.iter().position(|node| node.id == id)?;
        let _ = self.del_node_by_index(index);
        Some(index)
    }
    pub fn add_node_wh_id(&mut self, id: i32, neighbors: Vec<i32>) -> Result<(), String> {
        //проверка на уникальность
        if self.nodes.iter().any(|node| node.id == id) {
            return Err(format!("Вершина с ID {id} уже существует"));
        }

        //добовление соседям
        for node in &mut self.nodes {
            if neighbors.contains(&node.id) {
                node.neighbors.push(id);
            }
        }

        self.nodes.push(Node{id, neighbors});//создание самой заметки
        Ok(())
    }
    pub fn add_node(&mut self, neighbors: Vec<i32>) {
        let id = self.generate_id();
        for node in &mut self.nodes {
            if neighbors.contains(&node.id) {
                node.neighbors.push(id);
            }
        }

        self.nodes.push(Node{id, neighbors});

    }
    pub fn add_neighbors(&mut self, id: i32, neighbors: Vec<i32>){

        // находим node и добовляем ему соседей
        for node in &mut self.nodes {
            if node.id == id {
                if!node.neighbors.iter().any(|item| neighbors.contains(item)){
                    node.neighbors.extend_from_slice(&neighbors);
                    break;
                }
                else { println!("Вершина:{} уже имеет соседей из {neighbors:?}", node.id); return; }

            }
        }
        //находим всех соседей и им добовляем node
        for node in &mut self.nodes {
            if neighbors.contains(&node.id) {
                node.neighbors.push(id);
            }
        }
    }
    pub fn generate_id(&self) -> i32 {
        loop {
            let candidate = rand::rng().random_range(1..1_000_000);
            // Если кандидата нет среди существующих узлов — возвращаем его:
            if !self.nodes.iter().any(|n| n.id == candidate) {
                return candidate;
            }
        }
    }

    //БЛОК 4 алгоритмы графа
    pub fn dfs(&mut self, start_index: usize) -> Vec<(usize, String)> {
        let mut log = Vec::new();

        if start_index >= self.nodes.len() {
            return log;
        }

        let mut step = 1;
        let mut push_log = |idx: usize, msg: String| {
            log.push((idx, format!("{}. {}", step, msg)));
            step += 1;
        };

        push_log(
            usize::MAX,
            format!(
                "Начат обход в глубину (DFS) с вершины {}. Вершин: {}, рёбер: {}",
                self.nodes[start_index].id,
                self.nodes.len(),
                self.edges.len()
            ),
        );
        // Очищаем состояние перед новым обходом
        self.visited_index.clear();
        self.stack.clear();

        self.stack.push(start_index);
        push_log(
            start_index,
            format!("Старт: добавили вершину {} в стек", self.nodes[start_index].id),
        );

        while let Some(current_idx) = self.stack.pop() {
            if self.visited_index.contains(&current_idx) {
                continue;
            }

            self.visited_index.push(current_idx);
            let current_id = self.nodes[current_idx].id;
            push_log(current_idx, format!("Посетили вершину {}", current_id));

            // Собираем соседей по рёбрам (учитываем направленность и вес)
            let mut neighbors = Vec::new();
            for edge in &self.edges {
                if edge.from == current_idx {
                    neighbors.push((edge.to, edge.weight));
                } else if !edge.is_directed && edge.to == current_idx {
                    neighbors.push((edge.from, edge.weight));
                }
            }

            // Разворачиваем, чтобы при извлечении из стека (LIFO) идти в естественном порядке
            for (next_idx, weight) in neighbors.into_iter().rev() {
                if !self.visited_index.contains(&next_idx) {
                    self.stack.push(next_idx);
                    let stack_ids: Vec<String> = self
                        .stack
                        .iter()
                        .map(|&i| self.nodes[i].id.to_string())
                        .collect();

                    push_log(
                        next_idx,
                        format!(
                            "Из {} нашли соседа {} (вес: {}), в стек. Стек: [{}]",
                            current_id,
                            self.nodes[next_idx].id,
                            weight,
                            stack_ids.join(", ")
                        ),
                    );
                }
            }
        }

        let path: Vec<String> = self
            .visited_index
            .iter()
            .map(|&i| self.nodes[i].id.to_string())
            .collect();
        let total_steps = step - 1;
        log.push((
            usize::MAX,
            format!(
                "{}. Обход завершён! Посещено вершин: {} из {}. Порядок: {}. Кол-во шагов: {}",
                step,
                self.visited_index.len(),
                self.nodes.len(),
                path.join(" -> "),
                total_steps
            ),
        ));

        log
    }
    pub fn bfs(&mut self, start_index: usize) -> Vec<(usize, String)> {
        let mut log = Vec::new();

        if start_index >= self.nodes.len() {
            return log;
        }

        let mut step = 1;
        let mut push_log = |idx: usize, msg: String| {
            log.push((idx, format!("{}. {}", step, msg)));
            step += 1;
        };
        push_log(
            usize::MAX,
            format!(
                "Начат обход в ширину (BFS) с вершины {}. Вершин: {}, рёбер: {}",
                self.nodes[start_index].id,
                self.nodes.len(),
                self.edges.len()
            ),
        );

        // Очищаем состояние перед новым обходом
        self.visited_index.clear();
        self.queue.clear();

        self.visited_index.push(start_index);
        self.queue.push_back(start_index);
        push_log(
            start_index,
            format!("Старт: добавили вершину {} в очередь", self.nodes[start_index].id),
        );

        while let Some(current_idx) = self.queue.pop_front() {
            let current_id = self.nodes[current_idx].id;

            push_log(current_idx, format!("Посетили вершину {}", current_id));

            // Собираем соседей по рёбрам (учитываем направленность и вес)
            let mut neighbors = Vec::new();
            for edge in &self.edges {
                if edge.from == current_idx {
                    neighbors.push((edge.to, edge.weight));
                } else if !edge.is_directed && edge.to == current_idx {
                    neighbors.push((edge.from, edge.weight));
                }
            }

            for (next_idx, weight) in neighbors {
                if !self.visited_index.contains(&next_idx) {
                    self.visited_index.push(next_idx);
                    self.queue.push_back(next_idx);
                    let queue_ids: Vec<String> = self
                        .queue
                        .iter()
                        .map(|&i| self.nodes[i].id.to_string())
                        .collect();

                    push_log(
                        next_idx,
                        format!(
                            "Из {} нашли соседа {} (вес: {}), в очередь. Очередь: [{}]",
                            current_id,
                            self.nodes[next_idx].id,
                            weight,
                            queue_ids.join(", ")
                        ),
                    );
                }
            }
        }

        let path: Vec<String> = self
            .visited_index
            .iter()
            .map(|&i| self.nodes[i].id.to_string())
            .collect();

        let total_steps = step - 1;
        log.push((
            usize::MAX,
            format!(
                "{}. Обход завершён! Посещено вершин: {} из {}. Порядок: {}. Кол-во шагов: {}",
                step,
                self.visited_index.len(),
                self.nodes.len(),
                path.join(" -> "),
                total_steps
            ),
        ));

        log
    }

    //LEGACY

}

pub fn get_random()->f32{
    rand::rng().random_range(1..=30) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn del_node_updates_edge_indices_and_removes_incident() {
        let mut g = Graph::default();
        for id in 0..4 {
            g.add_node_wh_id(id, vec![]).unwrap();
        }
        g.add_edge(0, 1).unwrap();
        g.add_edge(1, 2).unwrap();
        g.add_edge(2, 3).unwrap();

        let removed = g.del_node_by_index(1).unwrap();
        assert_eq!(removed, 1);
        assert_eq!(g.nodes.len(), 3);
        assert_eq!(g.edges.len(), 1);
        assert_eq!(g.edges[0].from, 1);
        assert_eq!(g.edges[0].to, 2);
    }

    #[test]
    fn csv_loads_all_resource_formats_and_roundtrips_plain_edges() {
        let mut g = Graph::default();
        g.load_from_csv("resourses/matrix.csv", true).unwrap();
        assert_eq!(g.nodes.len(), 4);
        assert!(!g.edges.is_empty());

        g.load_from_csv("resourses/graph.csv", true).unwrap();
        assert_eq!(g.nodes.len(), 5);
        assert_eq!(g.nodes[0].id, 718820);
        assert_eq!(g.edges.len(), 1);

        g.load_from_csv("resourses/transp.csv", true).unwrap();
        assert_eq!(g.nodes.len(), 4);
        assert_eq!(g.edges[0].capacity, 10.0);
        assert_eq!(g.edges[0].flow, 10.0);

        // Roundtrip обычного ребра (capacity == 0.0, weight == 1.0)
        let mut g2 = Graph::default();
        g2.add_node_wh_id(10, vec![]).unwrap();
        g2.add_node_wh_id(20, vec![]).unwrap();
        g2.add_edge(0, 1).unwrap();

        let tmp = std::env::temp_dir().join("graph_algo_test_roundtrip.csv");
        g2.save_to_csv(&tmp).unwrap();
        let mut g3 = Graph::default();
        g3.load_from_csv(&tmp, true).unwrap();
        let _ = std::fs::remove_file(&tmp);

        assert_eq!(g3.nodes.len(), 2);
        assert_eq!(g3.nodes[0].id, 10);
        assert_eq!(g3.nodes[1].id, 20);
        assert_eq!(g3.edges.len(), 1);
        assert_eq!(g3.edges[0].weight, 1.0);
    }

    #[test]
    fn bfs_logs_visited_nodes_with_step_numbers() {
        let mut g = Graph::default();
        g.add_node_wh_id(1, vec![]).unwrap();
        g.add_node_wh_id(2, vec![]).unwrap();
        g.add_edge(0, 1).unwrap();

        let log = g.bfs(0);
        assert!(log.iter().any(|(idx, msg)| *idx == 0 && msg.contains("Посетили")));
        assert!(log.iter().any(|(idx, msg)| *idx == 1 && msg.contains("Посетили")));
        let last = log.last().unwrap();
        assert!(last.1.contains("Обход завершён!"));
        assert!(last.1.chars().next().unwrap().is_ascii_digit());
    }
}
