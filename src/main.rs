mod procs;
use anyhow::Result;
use ratatui::{
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Constraint, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Gauge, Paragraph, Row, Table},
    DefaultTerminal, Frame,
};
use std::collections::HashSet;
use std::time::{Duration, Instant};
use sysinfo::{Disks, System};

struct DiskInfo {
    mount: String,
    used_pct: f64,
    libre_gb: f64,
    total_gb: f64,
}

struct App {
    sys: System,
    disks: Vec<DiskInfo>,
}

// Verde < 60%, amarillo < 85%, rojo arriba de eso
fn color_por_uso(pct: f64) -> Color {
    if pct < 60.0 {
        Color::Green
    } else if pct < 85.0 {
        Color::Yellow
    } else {
        Color::Red
    }
}

fn leer_discos() -> Result<Vec<DiskInfo>> {
    let gb = 1_073_741_824.0;
    let disks = Disks::new_with_refreshed_list()?;
    let mut vistos = HashSet::new();
    let mut out = Vec::new();
    for d in &disks {
        if !vistos.insert(d.name().to_string_lossy().into_owned()) {
            continue;
        }
        let total = d.total_space() as f64 / gb;
        let libre = d.available_space() as f64 / gb;
        let used_pct = if total > 0.0 { (total - libre) / total * 100.0 } else { 0.0 };
        out.push(DiskInfo {
            mount: d.mount_point().display().to_string(),
            used_pct,
            libre_gb: libre,
            total_gb: total,
        });
    }
    Ok(out)
}

fn main() -> Result<()> {
    let mut sys = System::new_all()?;
    std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
    sys.refresh_all();
    let disks = leer_discos()?;
    let mut app = App { sys, disks };

    let mut terminal = ratatui::init(); // entra a modo pantalla completa
    let resultado = run(&mut terminal, &mut app);
    ratatui::restore(); // devuelve la terminal a la normalidad
    resultado
}

fn run(terminal: &mut DefaultTerminal, app: &mut App) -> Result<()> {
    let tick = Duration::from_secs(1);
    let mut ultimo = Instant::now();
    loop {
        terminal.draw(|f| dibujar(f, app))?;

        // Espera una tecla, pero máximo hasta el próximo refresco
        let espera = tick.saturating_sub(ultimo.elapsed());
        if event::poll(espera)? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press
                    && matches!(key.code, KeyCode::Char('q') | KeyCode::Esc)
                {
                    return Ok(());
                }
            }
        }

        if ultimo.elapsed() >= tick {
            app.sys.refresh_all();
            app.disks = leer_discos()?;
            ultimo = Instant::now();
        }
    }
}

fn dibujar(f: &mut Frame, app: &App) {
    let alto_discos = (app.disks.len() as u16) * 3;
    let zonas = Layout::vertical([
        Constraint::Length(3),           // CPU
        Constraint::Length(3),           // RAM
        Constraint::Length(alto_discos), // Discos
        Constraint::Min(6),              // Procesos
        Constraint::Length(1),           // Ayuda
    ])
    .split(f.area());

    // CPU
    let cpu = app.sys.global_cpu_usage() as f64;
    let gauge_cpu = Gauge::default()
        .block(Block::default().title(" CPU ").borders(Borders::ALL))
        .gauge_style(Style::default().fg(color_por_uso(cpu)))
        .ratio((cpu / 100.0).clamp(0.0, 1.0))
        .label(format!("{:.1}%", cpu));
    f.render_widget(gauge_cpu, zonas[0]);

    // RAM
    let gb = 1_073_741_824.0;
    let usada = app.sys.used_memory() as f64 / gb;
    let total = app.sys.total_memory() as f64 / gb;
    let pct_ram = if total > 0.0 { usada / total * 100.0 } else { 0.0 };
    let gauge_ram = Gauge::default()
        .block(Block::default().title(" RAM ").borders(Borders::ALL))
        .gauge_style(Style::default().fg(color_por_uso(pct_ram)))
        .ratio((pct_ram / 100.0).clamp(0.0, 1.0))
        .label(format!("{:.2} / {:.2} GB ({:.0}%)", usada, total, pct_ram));
    f.render_widget(gauge_ram, zonas[1]);

    // Discos: una barra por disco
    let filas_discos =
        Layout::vertical(vec![Constraint::Length(3); app.disks.len()]).split(zonas[2]);
    for (i, d) in app.disks.iter().enumerate() {
        let g = Gauge::default()
            .block(Block::default().title(format!(" Disco {} ", d.mount)).borders(Borders::ALL))
            .gauge_style(Style::default().fg(color_por_uso(d.used_pct)))
            .ratio((d.used_pct / 100.0).clamp(0.0, 1.0))
            .label(format!(
                "{:.1} GB libres de {:.1} GB ({:.0}% usado)",
                d.libre_gb, d.total_gb, d.used_pct
            ));
        f.render_widget(g, filas_discos[i]);
    }

    // Tabla de procesos
    let procs = procs::top_processes(&app.sys, 10);
    let filas = procs.iter().map(|p| {
        let color = if p.cpu > 50.0 {
            Color::Red
        } else if p.cpu > 20.0 {
            Color::Yellow
        } else {
            Color::Green
        };
        Row::new(vec![
            p.pid.to_string(),
            p.name.clone(),
            format!("{:.1}%", p.cpu),
            format!("{} MB", p.mem_mb),
        ])
        .style(Style::default().fg(color))
    });
    let tabla = Table::new(
        filas,
        [
            Constraint::Length(8),
            Constraint::Min(20),
            Constraint::Length(8),
            Constraint::Length(10),
        ],
    )
    .header(
        Row::new(vec!["PID", "Proceso", "CPU", "RAM"])
            .style(Style::default().add_modifier(Modifier::BOLD)),
    )
    .block(Block::default().title(" Top 10 procesos ").borders(Borders::ALL));
    f.render_widget(tabla, zonas[3]);

    // Ayuda
    f.render_widget(Paragraph::new(" q / Esc: salir  ·  se actualiza cada 1s"), zonas[4]);
}
