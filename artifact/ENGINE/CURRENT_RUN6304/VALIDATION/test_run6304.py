import sys
from pathlib import Path
R=Path(__file__).resolve().parents[2];sys.path.insert(0,str(R/'CURRENT_RUN6304'/'ZIWEI'))
from witness_provenance import *

def test_01_year(): assert bibliographic_anchor()['year']==1581
def test_02_id(): assert bibliographic_anchor()['identifier']=='子4051'
def test_03_title(): assert bibliographic_anchor()['title']=='新刻纂集紫微斗數捷覽四卷'
def test_04_printer_preference(): assert resolve_printer_name().value=='王洛川'
def test_05_variants_preserved(): assert set(resolve_printer_name().alternatives)=={'王洛川','王氏洛川','玉洛川','王德川'}
def test_06_no_alias_collapse(): assert resolve_printer_name().status=='PREFERRED_REPOSITORY_LABEL_NOT_ALIAS_COLLAPSE'
def test_07_holding_unresolved(): assert resolve_holding_location().status=='UNRESOLVED' and resolve_holding_location().value is None
def test_08_holdings_preserved(): assert set(resolve_holding_location().alternatives)=={'安徽省博物館','蘇州博物館'}
def test_09_not_scan_verified(): assert bibliographic_anchor()['scan_verified'] is False
def test_10_operator_blocked(): assert technical_operator_eligibility()['eligible'] is False
def test_11_rarity_not_repository_fact(): assert rarity_claim_status()=='UNVERIFIED_AS_REPOSITORY_FACT'
def test_12_repository_tier_wins(): assert TIER_RANK['REPOSITORY_LINKED_DATA_DIRECT']>TIER_RANK['PUBLISHER_FACSIMILE_DESCRIPTION']
