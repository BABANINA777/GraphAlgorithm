use rand::RngExt;
use std::fs::{self, File};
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
impl Edge {
    fn residual_capacity(&self) -> f32 {
        self.capacity - self.flow
    }
    pub fn is_saturated(&self) -> bool{
        self.residual_capacity() <= 0.0
    }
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
    pub queue: Vec<usize>,
}
impl Graph {
    //БЛОК 1 сохранение, загрузка
    pub fn save_to_csv<P: AsRef<Path>>(&self, path: P) -> std::io::Result<()> {
        let n = self.nodes.len();
        let mut grid = vec![vec![None::<(f32, f32)>; n]; n];

        for edge in &self.edges {
            if edge.from < n && edge.to < n {
                grid[edge.from][edge.to] = Some((edge.capacity, edge.flow));
                if !edge.is_directed {
                    grid[edge.to][edge.from] = Some((edge.capacity, edge.flow));
                }
            }
        }

        let file = File::create(path)?;
        let mut writer = BufWriter::new(file);

        for row in grid {
            let cells: Vec<String> = row
                .into_iter()
                .map(|cell| match cell {
                    Some((cap, flow)) if flow != 0.0 => format!("{}/{}", cap, flow),
                    Some((cap, _)) => format!("{}", cap),
                    None => "0".to_string(),
                })
                .collect();
            writeln!(writer, "{}", cells.join(","))?;
        }

        writer.flush()?;
        Ok(())
    }
    pub fn load_from_csv<P: AsRef<Path>>(&mut self, path: P, is_directed: bool) -> Result<(), String> {
        let file = File::open(path).map_err(|e| format!("Ошибка открытия файла: {}", e))?;
        let reader = BufReader::new(file);

        let mut matrix: Vec<Vec<(f32, f32)>> = Vec::new();

        for (line_idx, line_res) in reader.lines().enumerate() {
            let line = line_res.map_err(|e| format!("Ошибка чтения строки {}: {}", line_idx + 1, e))?;
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }

            let sep = if trimmed.contains(';') { ';' } else { ',' };
            let mut row = Vec::new();

            for (col_idx, raw_cell) in trimmed.split(sep).enumerate() {
                let cell = raw_cell.trim();
                let (capacity, flow) = Self::parse_cell(cell)
                    .map_err(|e| format!("Строка {}, столбец {}: {}", line_idx + 1, col_idx + 1, e))?;
                row.push((capacity, flow));
            }

            matrix.push(row);
        }

        let n = matrix.len();
        if n == 0 {
            return Err("CSV файл пуст".to_string());
        }

        for (i, row) in matrix.iter().enumerate() {
            if row.len() != n {
                return Err(format!(
                    "Матрица не квадратная: строка {} имеет {} элементов вместо {}",
                    i + 1,
                    row.len(),
                    n
                ));
            }
        }

        self.nodes.clear();
        self.edges.clear();
        self.visited_index.clear();
        self.stack.clear();
        self.queue.clear();

        for i in 0..n {
            self.nodes.push(Node {
                id: i as i32,
                neighbors: Vec::new(),
            });
        }

        for i in 0..n {
            for j in 0..n {
                let (capacity, flow) = matrix[i][j];
                if capacity > 0.0 {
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
            Ok(())
        } else {
            // Хотя бы один из индексов выходит за границы `self.nodes`
            Err(())
        }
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

        Ok(removed_id)
    }
    pub fn del_node_by_id(&mut self, id: i32) -> Option<usize> {
        let index = self.nodes.iter().position(|node| node.id == id);

        self.nodes.retain(|node| node.id != id);

        for node in self.nodes.iter_mut(){
            if node.neighbors.contains(&id){
                node.neighbors.retain(|&x| x != id);
            }
        }
        index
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
        self.queue.push(start_index);
        push_log(
            start_index,
            format!("Старт: добавили вершину {} в очередь", self.nodes[start_index].id),
        );

        while !self.queue.is_empty() {
            let current_idx = self.queue.remove(0);
            let current_id = self.nodes[current_idx].id;

            push_log(current_idx, format!("Обрабатываем вершину {}", current_id));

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
                    self.queue.push(next_idx);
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
                "Обход завершён! Посещено вершин: {} из {}. Порядок: {}. Кол-во шагов: {}",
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
