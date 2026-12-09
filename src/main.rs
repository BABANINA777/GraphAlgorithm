mod graph;
use graph::*;
use eframe::{egui};
use eframe::egui::Pos2;
use std::f64::consts::PI;
use crate::Menu::{ContextMenu, NodeMenu, EdgeMenu};


fn main() -> eframe::Result  {// возвращает результат работы программы в рантайм
    //Блок 1. создание и заполнение графа для теста
    let mut graph = Graph::default();

    graph.add_node(Vec::default());
    graph.add_node(Vec::default());
    let _ = graph.add_node_wh_id(1,Vec::default());
    let _ = graph.add_node_wh_id(2,Vec::default());
    let _ = graph.add_node_wh_id(3,Vec::default());
    let _ = graph.add_edge(0,1);

    println!("{graph:#?}");//вывод структуры в дебаг режиме

    // Создание gui
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])  // Начальная ширина и высота окна
            .with_min_inner_size([400.0, 300.0]) // Минимальный размер окна
            .with_title("GraphAlgorithm"),
        ..Default::default()
    };
    let graph_app = GraphApp::new(graph);

    eframe::run_native(
        "GraphAlgorithm",
        options,
        // Передает кучу-объект (Box): замыкание, которое владеет graph_app
        // и при вызове возвращает Ok(указатель в куче на сам объект graph_app)
        Box::new(|_cc| Ok(Box::new(graph_app))),
    )// функция запускает gui рантайм
}

//данные переданющиеся в рантайм
struct GraphApp {
    graph: Graph,
    scene_rect: egui::Rect,
    node_positions: Vec<Pos2>,
    context_menu_pos: Option<Menu>,
    input_window: InputWindow,
    selected_node_positions: Vec<(Pos2,usize)>,
    alghoritm_log: Vec<(usize, String)>,
    current_step: usize,
    //поля для отображения истока и стока транспортной сети
    drain: usize,
    sourse: usize,
    ford_snapshot: Vec<(Option<Vec<f32>>, Option<Vec<(usize, bool)>>)>,
}

//реализация трейта чтобы можно было дозаполнять граф по функции
impl Default for GraphApp {
    fn default() -> Self {
        Self{
            scene_rect: egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(2000.0, 2000.0)),
            graph: Graph::default(),
            node_positions: Vec::new(),
            context_menu_pos: None,
            input_window: InputWindow::default(),
            selected_node_positions: Vec::new(),
            alghoritm_log: Vec::new(),
            current_step: 0,
            drain: usize::MAX,
            sourse: usize::MAX,
            ford_snapshot: Vec::new(),
        }
    }
}

impl GraphApp {
    //LEGACY Методы
    fn draw_nodes(&self, painter: &egui::Painter) {
        //отрисовка на холсте всех точек. Заходит в граф, берет первую точку рисует ее, пишет на ней ее номер, помечает отрисованную точку, потом смотрит на соседей и рисует линию до соседа, потом его точку. помечает отрисованного соседа. когда все соседи отрисованны идет к след точки, отрисовка всегда начинается с проверки не рисовался ли уже точка с данным номером
        //настройка дизайна вершин
        let radius = 25.0;
        let fill_color = egui::Color32::from_rgb(60, 120, 220);
        let border = egui::Stroke::new(2.0, egui::Color32::WHITE);

        // Пробегаемся по всем вершинам и рисуем линии до соседей:
        for (index, node) in self.graph.nodes.iter().enumerate() {
            let start_pos = self.node_positions[index];

            for node_neighbor in &node.neighbors {
                match self.graph.nodes.iter().position(|n| n.id == *node_neighbor) {
                    Some(neighbor_index) => {
                        let end_pos = self.node_positions[neighbor_index];
                        //рисуем стрелку связи
                        painter.line_segment([start_pos, end_pos], egui::Stroke::new(4.0, egui::Color32::BLACK));
                    }
                    None => {}
                }
            }
        }
        // ПРОХОД 2: ВЕРШИНЫ (поверх линий)
        for (index, node) in self.graph.nodes.iter().enumerate() {
            let pos = self.node_positions[index];
            // 1. Рисуем кружок:
            painter.circle_filled(pos, radius, fill_color);
            painter.circle_stroke(pos, radius, border);
            // 2. Рисуем текст с номером:
            let label = format!("{}", node.id);
            painter.text(
                pos,
                egui::Align2::CENTER_CENTER,
                label,
                egui::FontId::proportional(16.0),
                egui::Color32::WHITE,
            );
        }
    }

    //при создании хранит координаты на холсте все точек добавленных в граф
    fn new(graph: Graph) -> Self {
        let scene_rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(2000.0, 2000.0));
        let mut app = GraphApp {
            scene_rect,
            graph,
            node_positions: Vec::new(),
            context_menu_pos: None,
            input_window: InputWindow::default(),
            selected_node_positions: Vec::new(),
            alghoritm_log: Vec::new(),
            current_step: 0,
            drain: usize::MAX,
            sourse: usize::MAX,
            ford_snapshot: Vec::new(),
        };
        let center = app.scene_rect.center();
        app.node_positions = app.calculate_cord(center);
        app
    }
    fn calculate_cord(&self, canvas_center: Pos2)->Vec<Pos2>{
        //формула коорд вершин из графа. первый круг по центру, запоминаем его координаты. расчитываем координаты кругов вокруг него, смотрим чтобы каждый был к другому не ближе 50px. метод возвращяет координаты всех кругов
        if self.graph.nodes.len() == 1{
            return vec![canvas_center];
        }
        else if self.graph.nodes.len() == 0{
            return vec![];
        }
        else {
            let mut cord_vec : Vec<Pos2> = vec![canvas_center];
            let mut remaining_count = self.graph.nodes.len() - 1;
            let d :f64 = 200.0;
            let mut r :f64 = 0.0;

            while remaining_count > 0 {
                r += d;
                let a_min : f64 = 2.0*(d / (2.0 * r)).asin();
                let n_max = ((2.0*PI)/a_min).floor() as usize;
                if remaining_count >= n_max{
                    let mut current_a :f64 = 0.0;
                    for _ in 0..n_max{
                        let x : f64 = canvas_center.x as f64 + r*current_a.cos();
                        let y : f64 = canvas_center.y as f64 + r*current_a.sin();
                        cord_vec.push(Pos2::new(x as f32,y as f32));
                        current_a += a_min;
                    }
                    remaining_count -= n_max;
                }
                else if remaining_count < n_max{
                    let mut current_a :f64 = 0.0;
                    for _ in 0..remaining_count{
                        let x : f64 = canvas_center.x as f64 + r*current_a.cos();
                        let y : f64 = canvas_center.y as f64 + r*current_a.sin();
                        cord_vec.push(Pos2::new(x as f32,y as f32));
                        current_a += a_min;
                    }
                    break
                }
            }
            cord_vec
        }
    }
    pub fn open_and_load_graph(&mut self, canvas_center: egui::Pos2) {
        let file_path = rfd::FileDialog::new()
            .add_filter("CSV таблицы", &["csv"])
            .set_directory("resourses")
            .pick_file();

        if let Some(path) = file_path {
            let is_directed = true; // или бери настройку направленности из состояния приложения, если есть
            match self.graph.load_from_csv(&path, is_directed) {
                Ok(()) => {
                    self.node_positions = self.calculate_cord(canvas_center);
                    self.selected_node_positions.clear();
                    self.context_menu_pos = None;
                    self.alghoritm_log.clear();
                    self.ford_snapshot.clear();
                    self.current_step = 0;
                    self.sourse = usize::MAX;
                    self.drain = usize::MAX;
                }
                Err(err) => {
                    eprintln!("Ошибка загрузки графа: {}", err);
                }
            }
        }
    }

    pub fn save_graph_dialog(&self) {
        let file_path = rfd::FileDialog::new()
            .add_filter("CSV таблицы", &["csv"])
            .set_directory("resourses")
            .set_file_name("graph.csv")
            .save_file();

        if let Some(path) = file_path {
            if let Err(e) = self.graph.save_to_csv(path) {
                eprintln!("Ошибка сохранения CSV: {}", e);
            }
        }
    }

    fn  edge_segment(&self, edge: &Edge) -> (Pos2, Pos2) {
        let start_pos = self.node_positions[edge.from];
        let end_pos = self.node_positions[edge.to];

        let has_opposite = edge.is_directed
            && self
                .graph
                .edges
                .iter()
                .any(|other| other.is_directed && other.from == edge.to && other.to == edge.from);

        if has_opposite {
            let diff = end_pos - start_pos;
            if diff.length_sq() > 1e-4 {
                let dir = diff.normalized();
                let perp = egui::vec2(-dir.y, dir.x) * 8.0;
                return (start_pos + perp, end_pos + perp);
            }
        }

        (start_pos, end_pos)
    }

    // МЕТОДЫ КАЖДОГО КАДРА
    fn draw_nodes_and_edges(&self, painter: &egui::Painter) {
        let radius = 25.0;
        let fill_color = egui::Color32::from_rgb(60, 120, 220);

        // ПРОХОД 1: РЕБРА
        for edge in &self.graph.edges {
            let (start_pos, end_pos) = self.edge_segment(edge);
            painter.line_segment([start_pos,end_pos],egui::Stroke::new(4.0, egui::Color32::BLACK));

            //Отрисовка стрелки
            if edge.is_directed {
                let diff = end_pos - start_pos;
                if diff.length_sq() > 1e-4 {
                    let dir = diff.normalized(); // Вычисляем единичный вектор направления ребра, чтобы привязать геометрию стрелки к его наклону.
                    let tip = end_pos - dir * radius; // Смещаем остриё от центра целевой вершины назад на её радиус (25.0), чтобы наконечник лежал ровно на границе круга и не перекрывался заливкой узла.
                    // Задаём угол раскрытия в радианах (~28.6°) и длину перьев для сохранения читаемых пропорций при толщине линии 4.0.
                    let angle = 0.5;
                    let len = 14.0;
                    // Откладываем перья назад от острия, поворачивая вектор направления по часовой и против часовой стрелки.
                    let left = tip - (egui::emath::Rot2::from_angle(angle) * dir) * len;
                    let right = tip - (egui::emath::Rot2::from_angle(-angle) * dir) * len;

                    // Используем обводку идентичную основному ребру, чтобы стрелка воспринималась как его цельное продолжение.
                    let stroke = egui::Stroke::new(4.0, egui::Color32::BLACK);
                    painter.line_segment([tip, left], stroke);
                    painter.line_segment([tip, right], stroke);
                }
            }

            //Отрисовка flow / capacity
            let diff = end_pos - start_pos;
            let has_len = diff.length_sq() > 1e-4;
            if has_len {
                let mid = start_pos.lerp(end_pos, 0.5);
                // 2. Сдвиг перпендикулярно ребру вверх/вбок, чтобы текст не сидел прямо на чёрной линии
                let dir = diff.normalized();
                let normal = egui::vec2(-dir.y, dir.x);
                let text_pos = mid + normal * 12.0;

                // 3. Формируем строку поток / пропускная способность
                let text = format!("{:.0}/{:.0}", edge.flow, edge.capacity);
                let font = egui::FontId::proportional(14.0);

                // 5. Сами цифры
                painter.text(
                    text_pos,
                    egui::Align2::CENTER_CENTER,
                    text,
                    font,
                    egui::Color32::from_rgb(230, 72, 72),
                );
            }
        }

        // ПРОХОД 2: ВЕРШИНЫ
        for (index, node) in self.graph.nodes.iter().enumerate() {
            let pos = self.node_positions[index];
            let (node_fill, node_type) = if index == self.drain {
                (egui::Color32::from_rgb(150, 75, 0), "\nСток")
            } else if index == self.sourse {
                (egui::Color32::from_rgb(0, 168, 232), "\nИсток")
            } else {
                (fill_color, "")
            };

            // 1. Рисуем кружок:
            painter.circle_filled(pos, radius, node_fill);
            // 2. Рисуем текст с номером и ролью:
            let label = format!("{}{}", node.id, node_type);
            painter.text(
                pos,
                egui::Align2::CENTER_CENTER,
                label,
                egui::FontId::proportional(16.0),
                egui::Color32::WHITE,
            );
        }
    }

    //вызывается каждую секунду и обрабатывает нажатие кликов по сцене
    fn handle_canvas_click(&mut self, ui: &mut egui::Ui, world_bounds : egui::Rect){
        let response = ui.allocate_rect(world_bounds, egui::Sense::click());
        //Правый клик
        if response.secondary_clicked() {
            let cursor_cord : Option<Pos2> = response.interact_pointer_pos();
            match cursor_cord {
                Some(cursor_cord_pos) => {
                    //ксли кликнули на вершину
                    for (index, node_cord) in self.node_positions.iter().enumerate(){
                        if (cursor_cord_pos.distance(*node_cord))<=25.0 {  //если кликнули на вершину
                            self.context_menu_pos = Some(NodeMenu((cursor_cord_pos,index)));
                            return;
                        }
                        else if (cursor_cord_pos.distance(*node_cord))<50.0{//если кликнули рядом с вершиной
                            self.context_menu_pos = None;
                            return;
                        }
                        else if (cursor_cord_pos.distance(*node_cord))>=50.0 {
                            continue;
                        }
                    }
                    //Если кликнули на ребро
                    let edge_hit_threshold = 8.0;
                    for (index, edge) in self.graph.edges.iter().enumerate() {
                        let (start_pos, end_pos) = self.edge_segment(edge);

                        if self.dist_to_segment(cursor_cord_pos, start_pos, end_pos) <= edge_hit_threshold {
                            // Замените EdgeMenu на ваш вариант enum для меню ребра
                            self.context_menu_pos = Some(EdgeMenu((cursor_cord_pos, index)));
                            return;
                        }
                    }

                    // Если не попали ни в вершину, ни в ребро — открываем обычное меню канваса
                    self.context_menu_pos = Some(ContextMenu(cursor_cord_pos));
                }
                None => {return;}
            }
        }
        //левый клик
        else if response.clicked() {
            self.context_menu_pos = None;

            if let Some(cursor_cord_pos) = response.interact_pointer_pos() {
                let mut hit_node = false;
                for (index, node_cord) in self.node_positions.iter().enumerate() {
                    // Если кликнули на вершину
                    if cursor_cord_pos.distance(*node_cord) <= 25.0 {
                        hit_node = true;
                        let target = (*node_cord, index);

                        // Проверяем, есть ли этот кортеж в списке выделенных
                        if self.selected_node_positions.contains(&target) {
                            // Если уже была выделена — удаляем (снимаем выделение)
                            self.selected_node_positions.retain(|&c| c != target);
                        } else {
                            // Если не была выделена и выбрано меньше 2 вершин — добавляем
                            if self.selected_node_positions.len() <= 1 {
                                self.selected_node_positions.push(target);
                            }
                        }

                        // Выходим из цикла, чтобы при наложении вершин не выделить две сразу
                        break;
                    }
                }
                if !hit_node {
                    self.selected_node_positions.clear();
                }
            }
        }
        return
    }
    fn draw_menu(&mut self, ui: &mut egui::Ui) {
        match self.context_menu_pos {
            Some(current_menu) => {
                match current_menu {
                    ContextMenu(world_pos) => {
                        let transform = ui.ctx().layer_transform_to_global(ui.layer_id());
                        let screen_pos = transform.map(|t| t * world_pos).unwrap_or(world_pos);
                        let menu_pos = screen_pos + egui::vec2(10.0, 0.0);
                        egui::Area::new(egui::Id::unique("canvas_context_menu"))
                            .fixed_pos(menu_pos)
                            .show(ui.ctx(), |ui| {
                                // Frame::popup добавляет стандартный фон, рамку и тень меню
                                egui::Frame::popup(ui.style()).show(ui, |ui| {
                                    if ui.button("Добавить вершину").clicked() {
                                        //маленькое окошечко с вводом делаемого id, если id не ввели вызывается add_node
                                        self.input_window.new_node_id_input.clear();                 // Очищаем поле ввода от прошлых значений
                                        self.input_window.error_msg = None;
                                        self.input_window.focus_input = true;
                                        self.input_window.show_add_node_window = true;               // Открываем окошко
                                        self.context_menu_pos = None; // Закрываем меню после нажатия
                                        self.input_window.pending_node_pos = Some(world_pos);// передаем координаты клика
                                    }
                                });
                            });
                    }
                    NodeMenu(pos_and_index) => {
                        let transform = ui.ctx().layer_transform_to_global(ui.layer_id());
                        let screen_pos = transform.map(|t| t * pos_and_index.0).unwrap_or(pos_and_index.0);
                        let menu_pos = screen_pos + egui::vec2(10.0, 0.0);
                        egui::Area::new(egui::Id::unique("canvas_node_menu"))
                            .fixed_pos(menu_pos)
                            .show(ui.ctx(), |ui| {
                                egui::Frame::popup(ui.style()).show(ui, |ui| {
                                    if ui.button("Удалить вершину").clicked() {
                                        let removed_idx = pos_and_index.1;
                                        if self.graph.del_node_by_index(removed_idx).is_ok() {
                                            self.node_positions.remove(removed_idx);
                                            Self::shift_index_on_remove(&mut self.sourse, removed_idx);
                                            Self::shift_index_on_remove(&mut self.drain, removed_idx);
                                            self.selected_node_positions.clear();
                                            self.alghoritm_log.clear();
                                            self.ford_snapshot.clear();
                                            self.current_step = 0;
                                            self.input_window.show_change_node_window = (false, 0);
                                            self.input_window.show_change_edge_window = (false, 0);
                                        }
                                        self.context_menu_pos = None; // Закрываем меню после нажатия
                                    }
                                    if ui.button("Изменить вершину").clicked() {
                                        let idx = pos_and_index.1;
                                        if let Some(node) = self.graph.nodes.get(idx) {
                                            self.input_window.new_node_id_input = node.id.to_string();
                                        } else {
                                            self.input_window.new_node_id_input.clear();
                                        }
                                        self.input_window.pending_node_role = if idx == self.sourse {
                                            NodeRole::Source
                                        } else if idx == self.drain {
                                            NodeRole::Drain
                                        } else {
                                            NodeRole::Normal
                                        };
                                        self.input_window.error_msg = None;
                                        self.input_window.focus_input = true;
                                        self.input_window.show_change_node_window = (true, idx);               // Открываем окошко, передаем index
                                        self.context_menu_pos = None; // Закрываем меню после нажатия
                                    }
                                });
                            });

                    }
                    EdgeMenu((world_pos, edge_index)) => {
                        let transform = ui.ctx().layer_transform_to_global(ui.layer_id());
                        let screen_pos = transform.map(|t| t * world_pos).unwrap_or(world_pos);
                        let menu_pos = screen_pos + egui::vec2(10.0, 0.0);

                        egui::Area::new(egui::Id::unique("canvas_edge_menu"))
                            .fixed_pos(menu_pos)
                            .show(ui.ctx(), |ui| {
                                egui::Frame::popup(ui.style()).show(ui, |ui| {
                                    // Получаем данные ребра по индексу
                                    if let Some(edge) = self.graph.edges.get(edge_index) {
                                        ui.label(format!("вес: {}", edge.weight));
                                        ui.label(format!("пропуск: {}", edge.capacity));
                                        ui.label(format!("текущий поток: {}", edge.flow));
                                    }

                                    ui.separator();

                                    // Кнопки в один ряд
                                    ui.horizontal(|ui| {
                                        if ui.button("Изменить").clicked() {
                                            if let Some(edge) = self.graph.edges.get(edge_index) {
                                                self.input_window.edge_weight_input = edge.weight.to_string();
                                                self.input_window.edge_capacity_input = edge.capacity.to_string();
                                                self.input_window.edge_flow_input = edge.flow.to_string();
                                            }
                                            self.input_window.error_msg = None;
                                            self.input_window.focus_input = true;
                                            self.input_window.show_change_edge_window = (true, edge_index);
                                            self.context_menu_pos = None;
                                        }

                                        if ui.button("Удалить").clicked() {
                                            if self.graph.remove_edge(edge_index).is_some() {
                                                self.alghoritm_log.clear();
                                                self.ford_snapshot.clear();
                                                self.current_step = 0;
                                                self.input_window.show_change_edge_window = (false, 0);
                                            }
                                            self.context_menu_pos = None;
                                        }
                                    });
                                });
                            });
                    }
                }
            }
            None => {}
        }
    }
    //отрисовывает посещенные вершины при выполнении алгоритма
    fn draw_visited_nodes(&self, painter: &egui::Painter) {
        if self.current_step == 0 {
            return;
        }

        let active_node = self
            .alghoritm_log
            .get(self.current_step - 1)
            .map(|(idx, _)| *idx);

        let radius = 25.0; // тот же радиус, что и у вершин
        let gray_color = egui::Color32::from_gray(140);

        for (node_idx, msg) in &self.alghoritm_log[..self.current_step] {
            if *node_idx == usize::MAX || Some(*node_idx) == active_node {
                continue;
            }

            if msg.contains("Посетили") {
                if let Some(&pos) = self.node_positions.get(*node_idx) {
                    painter.circle_filled(pos, radius, gray_color);
                    let mut node_type = "";
                    if *node_idx == self.drain{
                        node_type = "\nСток";
                    }
                    else if *node_idx == self.sourse{
                        node_type = "\nИсток";
                    }
                    let label = format!("{}{}", self.graph.nodes[*node_idx].id, node_type);
                    painter.text(
                        pos,
                        egui::Align2::CENTER_CENTER,
                        label,
                        egui::FontId::proportional(16.0),
                        egui::Color32::WHITE,
                    );
                }
            }
        }
    }

    //Ввод желаемых значений для ребра
    fn draw_edge_input_window(&mut self, ui: &mut egui::Ui) {
        // 1. Проверяем, нужно ли вообще показывать окно (.0 — флаг открыто/закрыто)
        if !self.input_window.show_change_edge_window.0 {
            return;
        }

        // Берём индекс редактируемого ребра из .1
        let edge_index = self.input_window.show_change_edge_window.1;

        // 2. Рисуем окно по центру экрана, запрещаем сворачивание и изменение размера
        egui::Window::new("Изменить ребро")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ui.ctx(), |ui| {
                // 3. Поля ввода, привязанные к строкам в self.input_window
                ui.label("Вес:");
                let weight_resp = ui.text_edit_singleline(&mut self.input_window.edge_weight_input);

                // Автофокус на первое поле при открытии; сразу сбрасываем флаг, чтобы не дёргать каждый кадр
                if self.input_window.focus_input {
                    weight_resp.request_focus();
                    self.input_window.focus_input = false;
                }

                ui.label("Пропускная способность:");
                let cap_resp = ui.text_edit_singleline(&mut self.input_window.edge_capacity_input);

                ui.label("Текущий поток:");
                let flow_resp = ui.text_edit_singleline(&mut self.input_window.edge_flow_input);

                // 4. Условие сохранения по Enter: фокус ушёл с одного из полей и в этот кадр нажат Enter
                let enter_pressed = (weight_resp.lost_focus()
                    || cap_resp.lost_focus()
                    || flow_resp.lost_focus())
                    && ui.input(|i| i.key_pressed(egui::Key::Enter));

                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    // 5. Сохранение: по клику на кнопку или по Enter
                    if ui.button("Сохранить").clicked() || enter_pressed {
                        // Убираем пробелы и пробуем распарсить каждое поле в f32
                        let weight = self.input_window.edge_weight_input.trim().parse::<f32>();
                        let capacity = self.input_window.edge_capacity_input.trim().parse::<f32>();
                        let flow = self.input_window.edge_flow_input.trim().parse::<f32>();

                        match (weight, capacity, flow) {
                            // Все три поля — валидные числа: обновляем ребро и закрываем окно
                            (Ok(w), Ok(c), Ok(f)) => {
                                if let Some(edge) = self.graph.edges.get_mut(edge_index) {
                                    edge.weight = if w >= 0.0 { w } else { 0.0 };
                                    edge.capacity = if c >= 0.0 { c } else { 0.0 };
                                    edge.flow = if f >= 0.0 && f <= c { f } else { 0.0 };
                                }
                                self.input_window.show_change_edge_window.0 = false;
                                self.input_window.error_msg = None;
                            }
                            // Хотя бы одно поле не распарсилось: окно остаётся, пишем текст ошибки
                            _ => {
                                self.input_window.error_msg =
                                    Some("Все значения должны быть числами (f32)".to_string());
                            }
                        }
                    }

                    // 6. Отмена: просто закрываем окно и чистим ошибку, ничего не меняя в графе
                    if ui.button("Отмена").clicked() {
                        self.input_window.show_change_edge_window.0 = false;
                        self.input_window.error_msg = None;
                    }
                });

                // Выводим текст ошибки красным, если он есть
                if let Some(error) = &self.input_window.error_msg {
                    ui.colored_label(egui::Color32::RED, error);
                }
            });
    }
    // рисует окошко ввода желаемого id при включенном флаге
    fn draw_node_input_window(&mut self, ui: &mut egui::Ui) {
        if self.input_window.show_add_node_window {
            // Создаем плавающее окошко по центру экрана
            egui::Window::new("Новое ID")
                .collapsible(false) // Убираем кнопку сворачивания
                .resizable(false)   // Запрещаем менять размер
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO) // Центрируем
                .show(ui.ctx(), |ui| {
                    ui.label("Введите ID (оставьте пустым для авто-ID):");

                    // Поле ввода текста
                    let response = ui.text_edit_singleline(&mut self.input_window.new_node_id_input);

                    // Запрашиваем фокус только при открытии окна, а не каждый кадр.
                    if self.input_window.focus_input {
                        response.request_focus();
                        self.input_window.focus_input = false;
                    }

                    // Проверяем: нажал ли пользователь кнопку "Создать" ИЛИ клавишу Enter в поле ввода
                    let enter_pressed = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                    ui.horizontal(|ui| {
                        if ui.button("Создать").clicked() || enter_pressed {
                            let trimmed = self.input_window.new_node_id_input.trim();

                            let add_result = if trimmed.is_empty() {
                                // Если поле пустое -> вызываем обычный add_node
                                self.graph.add_node(Vec::default()); // добавляем в граф
                                Ok(())
                            } else if let Ok(custom_id) = trimmed.parse::<i32>() {
                                // Если ввели корректное число -> вызываем add_node_wh_id
                                self.graph.add_node_wh_id(custom_id, Vec::default())
                            } else {
                                Err("ID должен быть целым числом".to_string())
                            };

                            if let Err(error) = add_result {
                                self.input_window.error_msg = Some(error);
                            } else {
                                if let Some(pos) = self.input_window.pending_node_pos {
                                    self.node_positions.push(pos);
                                }
                                self.input_window.show_add_node_window = false;
                                self.input_window.pending_node_pos = None;
                            }
                        }

                        if ui.button("Отмена").clicked() {
                            self.input_window.show_add_node_window = false;
                            self.input_window.pending_node_pos = None;
                            self.input_window.error_msg = None;
                        }
                    });
                    if let Some(error) = &self.input_window.error_msg {
                        ui.colored_label(egui::Color32::RED, error);
                    }
                });
        }
        else if self.input_window.show_change_node_window.0 {
            let edit_idx = self.input_window.show_change_node_window.1;
            // Создаем плавающее окошко по центру экрана
            egui::Window::new("Изменить вершину")
                .collapsible(false) // Убираем кнопку сворачивания
                .resizable(false)   // Запрещаем менять размер
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO) // Центрируем
                .show(ui.ctx(), |ui| {
                    ui.label("Введите ID (оставьте пустым для авто-ID):");
                    let response = ui.text_edit_singleline(&mut self.input_window.new_node_id_input); // Поле ввода текста

                    ui.label("Выберите тип вершины:");
                    ui.horizontal(|ui| {
                        ui.selectable_value(
                            &mut self.input_window.pending_node_role,
                            NodeRole::Normal,
                            "Обычная",
                        );
                        ui.selectable_value(
                            &mut self.input_window.pending_node_role,
                            NodeRole::Source,
                            "Исток",
                        );
                        ui.selectable_value(
                            &mut self.input_window.pending_node_role,
                            NodeRole::Drain,
                            "Сток",
                        );
                    });

                    // Запрашиваем фокус только при открытии окна, а не каждый кадр.
                    if self.input_window.focus_input {
                        response.request_focus();
                        self.input_window.focus_input = false;
                    }

                    // Проверяем: нажал ли пользователь кнопку "Сохранить" ИЛИ клавишу Enter в поле ввода
                    let enter_pressed = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                    ui.horizontal(|ui| {
                        if ui.button("Сохранить").clicked() || enter_pressed {
                            let trimmed = self.input_window.new_node_id_input.trim();

                            let add_result = if trimmed.is_empty() {
                                // Если поле пустое -> вызываем обычный change_node_by_index
                                self.graph.change_node_by_index(edit_idx);
                                Ok(())
                            } else if let Ok(custom_id) = trimmed.parse::<i32>() {
                                if self.graph.nodes.get(edit_idx).map(|n| n.id) == Some(custom_id) {
                                    Ok(())
                                } else {
                                    // Если ввели новое число -> вызываем change_node_by_index_wh_id
                                    self.graph.change_node_by_index_wh_id(edit_idx, custom_id)
                                }
                            } else {
                                Err("ID должен быть целым числом".to_string())
                            };

                            if let Err(error) = add_result {
                                self.input_window.error_msg = Some(error);
                            } else {
                                match self.input_window.pending_node_role {
                                    NodeRole::Source => {
                                        self.sourse = edit_idx;
                                        if self.drain == edit_idx {
                                            self.drain = usize::MAX;
                                        }
                                    }
                                    NodeRole::Drain => {
                                        self.drain = edit_idx;
                                        if self.sourse == edit_idx {
                                            self.sourse = usize::MAX;
                                        }
                                    }
                                    NodeRole::Normal => {
                                        if self.sourse == edit_idx {
                                            self.sourse = usize::MAX;
                                        }
                                        if self.drain == edit_idx {
                                            self.drain = usize::MAX;
                                        }
                                    }
                                }
                                self.input_window.show_change_node_window.0 = false;
                                self.input_window.new_node_id_input.clear();
                                self.input_window.error_msg = None;
                            }
                        }

                        if ui.button("Отмена").clicked() {
                            self.input_window.show_change_node_window.0 = false;
                            self.input_window.new_node_id_input.clear();
                            self.input_window.error_msg = None;
                        }
                    });
                    if let Some(error) = &self.input_window.error_msg {
                        ui.colored_label(egui::Color32::RED, error);
                    }
                });
        }
        else { return }
    }
    //рисует круг вокруг выбранных коорд
    fn draw_node_state(&self,painter: &egui::Painter) {
        // Проходим по всем координатам выделенных вершин
        for &node_pos in self.selected_node_positions.iter() {
            painter.circle_stroke(
                node_pos.0,                                      // Центр круга
                25.0,                                          // Радиус
                egui::Stroke::new(5.0, egui::Color32::YELLOW), // Обводка: толщина 5.0, жёлтый цвет
            );
        }
    }
    // ВСПОМОГАТЕЛЬНЫЕ МЕТОДЫ
    fn shift_index_on_remove(target: &mut usize, removed_idx: usize) {
        if *target == removed_idx {
            *target = usize::MAX;
        } else if *target != usize::MAX && *target > removed_idx {
            *target -= 1;
        }
    }
    fn create_edge(&mut self){
        //Если выбранно 2 вершины
        if self.selected_node_positions.len() == 2{
            let from = self.selected_node_positions[0].1;
            let to = self.selected_node_positions[1].1;
            if self.graph.add_edge(from, to).is_ok() {
                self.alghoritm_log.clear();
                self.ford_snapshot.clear();
                self.current_step = 0;
            }
            self.selected_node_positions = Vec::new();
        }
    }

    // Заполняет edge.flow значениями из снимка текущего шага Форда–Фалкерсона
    fn apply_flow_snapshot(&mut self) {
        if self.current_step == 0 || self.ford_snapshot.is_empty() {
            return;
        }
        let Some((Some(flows), _)) = self.ford_snapshot.get(self.current_step - 1) else {
            return;
        };
        for (edge, &flow) in self.graph.edges.iter_mut().zip(flows.iter()) {
            edge.flow = flow;
        }
    }

    // Рисует плывущие полоски по активным рёбрам текущего шага (жёлтые — прямо, аметистовые — откат назад)
    fn draw_active_flow_edges(&self, ui: &egui::Ui, painter: &egui::Painter) {
        if self.current_step == 0 || self.ford_snapshot.is_empty() {
            return;
        }
        let Some((_, Some(active_edges))) = self.ford_snapshot.get(self.current_step - 1) else {
            return;
        };
        if active_edges.is_empty() {
            return;
        }

        ui.ctx().request_repaint();

        let radius = 25.0;
        let dash_len = 12.0;
        let gap_len = 10.0;
        let period = dash_len + gap_len;
        let speed = 60.0;
        let time = ui.input(|i| i.time) as f32;
        let phase = (time * speed) % period;
        let amethyst = egui::Color32::from_rgb(153, 102, 204);

        for &(edge_idx, is_forward) in active_edges {
            let Some(edge) = self.graph.edges.get(edge_idx) else {
                continue;
            };
            let (p_from, p_to) = self.edge_segment(edge);
            let (start_pos, end_pos, color) = if is_forward {
                (p_from, p_to, egui::Color32::YELLOW)
            } else {
                (p_to, p_from, amethyst)
            };

            let diff = end_pos - start_pos;
            let dist = diff.length();
            if dist <= 2.0 * radius {
                continue;
            }

            let dir = diff / dist;
            let start = start_pos + dir * radius;
            let end = end_pos - dir * radius;
            let total_len = start.distance(end);

            let mut d = phase - period;
            while d < total_len {
                let t0 = d.max(0.0);
                let t1 = (d + dash_len).min(total_len);
                if t1 > t0 {
                    painter.line_segment(
                        [start + dir * t0, start + dir * t1],
                        egui::Stroke::new(3.5, color),
                    );
                }
                d += period;
            }
        }
    }

    //подсвечивет текущую вершину с которой работает алгоритм(если алгоритм запущен)
    fn highlight_node(&self, painter: &egui::Painter) {
        if self.current_step == 0 {
            return;
        }

        if let Some(&(node_idx, _)) = self.alghoritm_log.get(self.current_step - 1) {
            if node_idx == usize::MAX {
                return;
            }

            if let Some(&pos) = self.node_positions.get(node_idx) {
                let radius = 25.0;
                painter.circle_stroke(
                    pos,
                    radius + 3.0,
                    egui::Stroke::new(3.0, egui::Color32::GREEN),
                );
            }
        }
    }

    //ВСПОМОГАТЕЛЬНЫЕ МЕТОДЫ
    fn dist_to_segment(&self,p: egui::Pos2, a: egui::Pos2, b: egui::Pos2) -> f32 {
        let ab = b - a;
        let len_sq = ab.length_sq();

        // На случай, если обе вершины в одной точке
        if len_sq == 0.0 {
            return p.distance(a);
        }

        // Проекция точки p на прямую ab, ограниченная отрезком [0.0, 1.0]
        let t = ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0);
        let closest = a + ab * t;

        p.distance(closest)
    }
}

impl eframe::App for GraphApp {
    // Этот метод вызывается компилятором КАЖДЫЙ КАДР (60 раз в секунду):
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let left = egui::Panel::left("left_panel").exact_size(300.0);
        left.show(ui, |ui| {
            egui::ScrollArea::vertical()
                .max_height(ui.available_height() - 65.0)
                .show(ui, |ui| {
                    for (i, (_, text)) in self.alghoritm_log[..self.current_step].iter().enumerate() {
                        let rich_text = egui::RichText::new(text).size(18.0);
                        if i == self.current_step - 1 {
                            ui.colored_label(egui::Color32::BLUE, rich_text);
                        } else {
                            ui.label(rich_text);
                        }
                    }
                });

            // Выравниваем содержимое снизу вверх
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                ui.add_space(30.0);
                ui.horizontal(|ui| {
                    let btn_next = egui::Button::new(">|");
                    if ui.add_sized([30.0, 30.0], btn_next).clicked() {
                        if self.current_step+1 <= self.alghoritm_log.len(){
                            self.current_step +=1;
                        }

                    }

                    let btn_back = egui::Button::new("<|");
                    if ui.add_sized([30.0, 30.0], btn_back).clicked() {
                        if self.current_step > 0{
                            self.current_step -= 1;
                        }
                    }

                    let btn_reload = egui::Button::new("Сброс");
                    if ui.add_sized([30.0, 30.0], btn_reload).clicked() {
                        self.current_step = 0;
                        self.alghoritm_log.clear();
                        self.selected_node_positions.clear();
                        self.ford_snapshot.clear();
                        for edge in &mut self.graph.edges {
                            edge.flow = 0.0;
                        }
                    }
                });

            });
        });

        let bottom = egui::Panel::bottom("bottom_panel").exact_size(60.0);
        bottom.show(ui, |ui| {
            ui.horizontal(|ui| {

                let btn_load = egui::Button::new("Загрузить csv");
                let response_load = ui.add_sized([120.0, 40.0], btn_load);
                if response_load.clicked() {
                    self.open_and_load_graph(self.scene_rect.center());
                }

                let btn_save = egui::Button::new("Сохранить в csv");
                let response_save = ui.add_sized([120.0, 40.0], btn_save);
                if response_save.clicked() {
                    self.save_graph_dialog();
                }
                let btn_dfs = egui::Button::new("DFS");
                let dfs = ui.add_sized([100.0, 40.0], btn_dfs);
                if dfs.clicked() {
                    if self.selected_node_positions.len() == 1{
                        self.alghoritm_log = self.graph.dfs(self.selected_node_positions[0].1);
                        self.current_step = 1;
                        self.ford_snapshot.clear();
                        self.selected_node_positions.clear();
                        for (_, msg) in &self.alghoritm_log {
                            println!("{}", msg);
                        }
                    }

                }
                let btn_bfs = egui::Button::new("BFS");
                let bfs = ui.add_sized([100.0, 40.0], btn_bfs);
                if bfs.clicked() {
                    if self.selected_node_positions.len() == 1{
                        self.alghoritm_log = self.graph.bfs(self.selected_node_positions[0].1);
                        self.current_step = 1;
                        self.ford_snapshot.clear();
                        self.selected_node_positions.clear();
                        for (_, msg) in &self.alghoritm_log {
                            println!("{}", msg);
                        }
                    }
                }
                let btn_ford = egui::Button::new("Форд-Фалкенсон");
                let ford = ui.add_sized([200.0, 40.0], btn_ford);
                if ford.clicked() {
                    (self.alghoritm_log, self.ford_snapshot) = self.graph.ford_fulkerson(self.sourse,self.drain);
                    self.current_step = 1;
                    self.selected_node_positions.clear();
                    for (_, msg) in &self.alghoritm_log {
                        println!("{}", msg);
                    }
                }
            });
        });


        let central = egui::CentralPanel::default().frame(egui::Frame::new().fill(egui::Color32::WHITE));
        central.show(ui, |ui| { // передаем в show текущий ui и замыкание (структуру), принимающее новый ui.
            // Неявно компилятор создает структуру, которая хранит ссылку &mut self на наш GraphApp,
            // и реализует для неё трейт FnOnce с кодом из фигурных скобок.
            // В метод show передается сам экземпляр этой структуры по значению.

            //Блок 1. создаем сцену и определяем ее возможности в зависимости от зажатого Ctrl
            let is_ctrl_pressed = ui.input(|i| i.modifiers.command || i.modifiers.ctrl);//Проверяем, зажат ли сейчас Ctrl
            let scene = egui::Scene::new()// создаем сцену и передаем в нее структуры, если ctrl зажат то она позволит двигать сцену
                .zoom_range(0.1..=5.0)
                .sense(if is_ctrl_pressed {
                    egui::Sense::drag()
                } else {
                    egui::Sense::hover()
                });

            //Блок 2. делаем копию Rect, рисуем на ней.
            let mut scene_rect = self.scene_rect;

            scene.show(ui, &mut scene_rect, |ui| {
                // Внутри этого замыкания ui работает уже в МЕСТНЫХ координатах сцены!
                let world_bounds = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(2000.0, 2000.0));

                self.handle_canvas_click(ui, world_bounds);
                self.create_edge();
                self.apply_flow_snapshot();

                let painter = ui.painter();
                //рисуем рамку границ всего нашего мира (2000x2000)
                painter.rect_stroke(
                    world_bounds,
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::LIGHT_GRAY),
                    egui::StrokeKind::Inside,
                );
                self.draw_nodes_and_edges(painter);
                self.draw_active_flow_edges(ui, painter);
                self.draw_visited_nodes(painter);
                self.highlight_node(painter);
                self.draw_node_state(painter);
                self.draw_menu(ui);
            });
            self.scene_rect = scene_rect;//Возвращяем копию в состояние приложения
            self.draw_node_input_window(ui);
            self.draw_edge_input_window(ui);
        });
    }
}

#[derive(Clone, Copy, PartialEq)]
enum NodeRole {
    Normal,
    Source,
    Drain,
}

#[derive(Clone, Copy)]
enum Menu{
    ContextMenu(eframe::egui::Pos2),
    NodeMenu((eframe::egui::Pos2, usize)),
    EdgeMenu((eframe::egui::Pos2, usize)),
}
struct InputWindow{
    show_change_node_window: (bool,usize),     // Флаг: открыто ли окошко ввода изменения ID Число: индекс меняемого node
    show_add_node_window: bool,        // Флаг: открыто ли окошко ввода нового ID
    new_node_id_input: String,         // Буфер для текста, который вводит пользователь
    pending_node_pos: Option<Pos2>,    // Запоминаем координаты клика в мире графа
    pending_node_role: NodeRole,
    error_msg: Option<String>,
    focus_input: bool,
    pub show_change_edge_window: (bool, usize),
    pub edge_weight_input: String,
    pub edge_capacity_input: String,
    pub edge_flow_input: String,
}
impl Default for InputWindow{
    fn default()->Self{
        InputWindow{
            show_change_node_window: (false,0),
            show_add_node_window: false,
            new_node_id_input: "".to_string(),
            pending_node_pos: None,
            pending_node_role: NodeRole::Normal,
            error_msg: None,
            focus_input: false,

            show_change_edge_window: (false,0),
            edge_weight_input: String::new(),
            edge_capacity_input: String::new(),
            edge_flow_input: String::new(),
        }
    }
}



