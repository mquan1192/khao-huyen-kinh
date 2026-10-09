def direct_witness_ready(record):
    return bool(record.get('facsimile_page_bytes') and record.get('page_locator') and record.get('transcription'))
def status(record):
    if direct_witness_ready(record): return 'DIRECT_WITNESS_READY'
    if record.get('holding_or_facsimile_locator'): return 'SOURCE_LOCATED_ACCESS_RESTRICTED'
    return 'BLOCKED_BY_SOURCE'
def can_promote_operator(record): return direct_witness_ready(record)
def preserve_imprint_variant(a,b): return {'state':'WITNESS_READING_CONFLICT','readings':tuple(dict.fromkeys((a,b)))}
