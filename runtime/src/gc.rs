/// Tri-color mark-and-sweep garbage collector.
/// Used only when `RuntimeConfig::enable_gc = true` (scripting/REPL mode).
/// Systems-mode programs use ARC + linear types, bypassing this entirely.

use std::collections::HashSet;

pub struct Gc {
    objects: Vec<GcObject>,
    roots: Vec<usize>,
    heap_bytes: usize,
    max_heap: usize,
}

struct GcObject {
    data: GcData,
    color: Color,
    size: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Color { White, Gray, Black }

enum GcData {
    Str(String),
    List(Vec<usize>),  // indices into objects vec
    Struct { type_id: u32, fields: Vec<usize> },
}

impl Gc {
    pub fn new(max_heap: usize) -> Self {
        Self { objects: Vec::new(), roots: Vec::new(), heap_bytes: 0, max_heap }
    }

    pub fn alloc_str(&mut self, s: String) -> usize {
        let size = s.len() + std::mem::size_of::<String>();
        self.objects.push(GcObject { data: GcData::Str(s), color: Color::White, size });
        self.heap_bytes += size;
        let idx = self.objects.len() - 1;
        if self.heap_bytes > self.max_heap { self.collect(); }
        idx
    }

    pub fn collect(&mut self) {
        // Mark phase: grey all roots
        let mut gray = self.roots.clone();
        for id in &mut gray { self.objects[*id].color = Color::Gray; }

        // Propagate: turn gray → black and grey their children
        while let Some(id) = gray.pop() {
            let children: Vec<usize> = match &self.objects[id].data {
                GcData::List(items) => items.clone(),
                GcData::Struct { fields, .. } => fields.clone(),
                _ => Vec::new(),
            };
            self.objects[id].color = Color::Black;
            for child in children {
                if self.objects[child].color == Color::White {
                    self.objects[child].color = Color::Gray;
                    gray.push(child);
                }
            }
        }

        // Sweep phase: collect white objects
        let mut freed = 0usize;
        for obj in &mut self.objects {
            if obj.color == Color::White {
                freed += obj.size;
            }
        }
        self.objects.retain(|o| o.color != Color::White);
        self.heap_bytes -= freed;

        // Reset colors
        for obj in &mut self.objects { obj.color = Color::White; }

        tracing::debug!("GC: freed {freed} bytes, heap now {} bytes", self.heap_bytes);
    }
}
