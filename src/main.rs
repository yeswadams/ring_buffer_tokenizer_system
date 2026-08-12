struct DataPacket {
    id: u64,
    payload: String,
}

struct EngineMetrics {
    processed_bytes: usize,
    is_active: bool,
}

fn main() {
    let mut metrics = EngineMetrics {
        processed_bytes: 0,
        is_active: true,
    };

    let packet = DataPacket {
        id: 1024,
        payload: String::from("Engine_START_INIT_STREAM_SECURE_TOKEN_ACK"),
    };

    println!("--- Step 1: Initializing Zero-Copy Processing Pipeline ---");

    let DataPacket { id, payload } = packet;
    println!("Processing Packet ID: {}", id);

    let payload: &str = payload.trim();

    let token_validity_score = {
        if payload.contains("SECURE") {
            100
        } else {
            0
        }
    };

    metrics.processed_bytes += payload.len();
    metrics.is_active = token_validity_score > 50;

    println!("Execution Pipeline Complete");
    println!("Metrics -> Bytes Processed: {}, Active Status: {}", metrics.processed_bytes, metrics.is_active);

    // Un-commenting the line below triggers an immediate compile-time panic (Use of moved value).
    // println!("Original packet payload length: {}", packet.payload.len());
}