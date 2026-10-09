"""Run6304: field-level provenance guard for the 1581 Jielan witness."""
from dataclasses import dataclass
from typing import Tuple

TIER_RANK={
    'REPOSITORY_LINKED_DATA_DIRECT':50,
    'ACADEMIC_SECONDARY_QUOTED_CLAIM':30,
    'PUBLISHER_FACSIMILE_DESCRIPTION':20,
    'CATALOG_AGGREGATOR_LEAD':10,
    'PRACTITIONER_SECONDARY_LEAD':10,
    'PUBLISHER_CLAIM_NOT_REPOSITORY_FACT':5,
    'LEGACY_UNVERIFIED_LEAD':0,
}
ANCHOR={
    'title':'新刻纂集紫微斗數捷覽四卷','identifier':'子4051','year':1581,
    'date_label':'明萬曆九年','printer_place':'金陵書坊','printer_name':'王洛川',
    'edition':'刻本','scan_verified':False,'operator_eligible':False,
    'source_tier':'REPOSITORY_LINKED_DATA_DIRECT',
}
PRINTER_EVIDENCE=(
    ('王洛川','REPOSITORY_LINKED_DATA_DIRECT'),
    ('王氏洛川','PUBLISHER_FACSIMILE_DESCRIPTION'),
    ('玉洛川','ACADEMIC_SECONDARY_QUOTED_CLAIM'),
    ('王德川','LEGACY_UNVERIFIED_LEAD'),
)
HOLDING_EVIDENCE=(
    ('安徽省博物館','CATALOG_AGGREGATOR_LEAD'),
    ('蘇州博物館','PRACTITIONER_SECONDARY_LEAD'),
)

@dataclass(frozen=True)
class Resolution:
    field:str
    value:object
    status:str
    reason:str
    alternatives:Tuple[str,...]=()

def resolve_printer_name()->Resolution:
    # Preferred *bibliographic label* follows the strongest direct repository record.
    vals=tuple(v for v,_ in PRINTER_EVIDENCE)
    best=max(PRINTER_EVIDENCE,key=lambda x:TIER_RANK[x[1]])
    return Resolution('printer_name',best[0],'PREFERRED_REPOSITORY_LABEL_NOT_ALIAS_COLLAPSE',
                      'direct Shanghai Library linked-data outranks secondary/index variants',vals)

def resolve_holding_location()->Resolution:
    return Resolution('holding_location',None,'UNRESOLVED',
                      'available holding claims are low-tier and conflict; no direct holding statement is established',
                      tuple(v for v,_ in HOLDING_EVIDENCE))

def rarity_claim_status()->str:
    return 'UNVERIFIED_AS_REPOSITORY_FACT'

def technical_operator_eligibility()->dict:
    return {'eligible':False,'status':'LOCATOR_ONLY_UNTIL_SCAN_OR_PASSAGE_COLLATION',
            'reason':'repository bibliography proves an edition anchor, not a technical rule reading'}

def bibliographic_anchor()->dict:
    return dict(ANCHOR)
