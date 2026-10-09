REQUIRED=('witness_id','repository','page_id','page_bytes_sha256','transcription','transcriber','confidence','provenance')
def eligible(packet): return all(packet.get(k) not in (None,'',False) for k in REQUIRED)
def stop_gate(packet): return 'READY_FOR_QA' if eligible(packet) else 'SKIPPED_BLOCKED_BY_TABLE_BYTES'
def may_impute_missing(): return False
def historical_claim(packet): return eligible(packet)
