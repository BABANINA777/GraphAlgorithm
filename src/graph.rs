use rand::RngExt;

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

pub fn get_random()->f32{
    rand::rng().random_range(1..=30) as f32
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
}
impl Graph {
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

    //Блок2 методы вершин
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
    //LEGACY
    
}
