def table_ready(packet):
    required=('repository','shelfmark','page_bytes','transcription','provenance','year_coverage')
    if any(k not in packet for k in required): return False
    return bool(packet['page_bytes'] and packet['transcription'] and packet['provenance'] and packet['year_coverage'])
def qualify(packet):
    return 'TABLE_EVIDENCE_READY' if table_ready(packet) else 'BLOCKED_BY_TABLE'
def may_use_modern_fallback(packet): return False
