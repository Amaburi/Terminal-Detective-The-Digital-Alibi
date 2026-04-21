use rand::seq::{IndexedRandom, SliceRandom};
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Suspect {
    pub name: String,
    pub occupation: String,
    pub ip_address: String,
    pub rfid_tag: String,
}

#[derive(Clone, Debug)]
pub struct CaseData {
    pub guilty_suspect: Suspect,
    pub motive: String,
    pub files: HashMap<String, String>,
    pub all_suspects: Vec<Suspect>,
}

pub fn generate_case() -> CaseData {
    let mut rng = rand::rng();

    let mut ip_pool = vec![
        "192.168.1.45", "10.0.0.102", "172.16.20.5", "192.168.0.222", "10.0.0.88",
        "192.168.1.10", "172.16.0.44", "10.0.0.150", "192.168.2.11", "172.16.20.99"
    ];
    let mut rfid_pool = vec![
        "RF-A19F", "RF-B200", "RF-C331", "RF-D4A2", "RF-E55B",
        "RF-F69C", "RF-G77D", "RF-H8E4", "RF-I9F5", "RF-J0A6"
    ];

    ip_pool.shuffle(&mut rng);
    rfid_pool.shuffle(&mut rng);

    let mut suspects_pool = vec![
        Suspect { name: "Dr. Aris Thorne".to_string(), occupation: "Quantum Physicist".to_string(), ip_address: ip_pool.pop().unwrap().to_string(), rfid_tag: rfid_pool.pop().unwrap().to_string() },
        Suspect { name: "Elena Rostova".to_string(), occupation: "Cybernetics Engineer".to_string(), ip_address: ip_pool.pop().unwrap().to_string(), rfid_tag: rfid_pool.pop().unwrap().to_string() },
        Suspect { name: "Marcus Vance".to_string(), occupation: "Financial Auditor".to_string(), ip_address: ip_pool.pop().unwrap().to_string(), rfid_tag: rfid_pool.pop().unwrap().to_string() },
        Suspect { name: "Cipher-9".to_string(), occupation: "Rogue AI Broker".to_string(), ip_address: ip_pool.pop().unwrap().to_string(), rfid_tag: rfid_pool.pop().unwrap().to_string() },
        Suspect { name: "Lila Chen".to_string(), occupation: "Biotech Researcher".to_string(), ip_address: ip_pool.pop().unwrap().to_string(), rfid_tag: rfid_pool.pop().unwrap().to_string() },
    ];

    suspects_pool.shuffle(&mut rng);
    let current_suspects: Vec<Suspect> = suspects_pool.into_iter().take(3).collect();
    let guilty_suspect = current_suspects.choose(&mut rng).unwrap().clone();

    let motives = vec![
        "Financial Ruin (Debt of 4.2M Credits)".to_string(),
        "Corporate Espionage (Contract with Rival Corp)".to_string(),
        "Ideological Extremism (Anti-Tech Manifesto)".to_string(),
        "Revenge (Fired 2 weeks ago)".to_string(),
        "COVERUP: Hiding illegal genetic modifications".to_string(),
    ];
    let motive = motives.choose(&mut rng).unwrap().clone();

    let mut files: HashMap<String, String> = HashMap::new();

    // Generate dossiers
    for s in &current_suspects {
        let filename = format!("/suspects/{}.txt", s.name.to_lowercase().replace(" ", "_").replace(".", ""));
        let content = format!("NAME: {}\nOCCUPATION: {}\nIP ADDRESS: {}\nRFID TAG: {}\nSTATUS: ACTIVE", s.name, s.occupation, s.ip_address, s.rfid_tag);
        files.insert(filename, content);
    }

    use rand::RngExt;

    let evidence_types = vec!["financial", "security", "network"];
    let ev_type = evidence_types.choose(&mut rng).unwrap();

    let mut security_log = String::new();
    let mut network_log = String::new();
    let mut financial_log = String::new();

    // Generate massive dummy logs
    for i in 1..200 {
        security_log.push_str(&format!("01:{:02} AM - SEC-NODE-{:02} ROUTINE CHECK... OK\n", i % 60, rng.random_range(10..99)));
        network_log.push_str(&format!("02:{:02} AM - PING RESPONSE {}ms TO {:03}.16.20.{}\n", i % 60, rng.random_range(1..50), rng.random_range(10..150), i%50));
        financial_log.push_str(&format!("TX-{:04}: BATCH RECONCILIATION... PROCESSED\n", i + 1000));
    }

    let evidence_index = rng.random_range(50..150);

    let mut sec_lines: Vec<&str> = security_log.lines().collect();
    let mut net_lines: Vec<&str> = network_log.lines().collect();
    let mut fin_lines: Vec<&str> = financial_log.lines().collect();

    let critical_sec = format!("02:30 AM (CRITICAL): Server room physical breach. RFID TAG USED: {}", guilty_suspect.rfid_tag);
    let critical_net = format!("03:00 AM (CRITICAL): Massive data exfiltration to external node. ORIGIN IP: {}", guilty_suspect.ip_address);
    let critical_fin = format!("TX-9999 (CRITICAL): Unauthorized transfer of 4.2M Credits detected. SOURCE IP: {}", guilty_suspect.ip_address);

    if *ev_type == "security" {
        sec_lines.insert(evidence_index, &critical_sec);
    }
    if *ev_type == "network" {
        net_lines.insert(evidence_index, &critical_net);
    }
    if *ev_type == "financial" {
        fin_lines.insert(evidence_index, &critical_fin);
    }

    files.insert("/logs/financial.log".to_string(), fin_lines.join("\n"));
    files.insert("/logs/security.log".to_string(), sec_lines.join("\n"));
    files.insert("/logs/network.log".to_string(), net_lines.join("\n"));

    files.insert("/emails/inbox_ceo.txt".to_string(), "From: Unknown\nTo: CEO\nMessage: The payload is ready. We proceed tonight. Keep them distracted.\n".to_string());

    CaseData {
        guilty_suspect,
        motive,
        files,
        all_suspects: current_suspects,
    }
}
