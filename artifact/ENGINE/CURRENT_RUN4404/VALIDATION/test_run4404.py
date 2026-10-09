import sys
from pathlib import Path
HERE=Path(__file__).resolve()
ROOT=HERE.parents[2]
sys.path.insert(0,str(ROOT/"CURRENT_RUN4404"/"ZIWEI"))
sys.path.insert(0,str(ROOT/"CURRENT_RUN4404"/"SEQUENCE"))
sys.path.insert(0,str(ROOT/"CURRENT_RUN4354"/"SEQUENCE"))

from ziwei_natal_core import *
from feature_registry import dataset_fingerprint, split_manifest, FeatureDefinition
from metrics import set_metrics, ranked_candidate_metrics, uniform_random_candidate_sets
from sequence_core import Observation, NumberSpace, Dataset, rolling_origin_splits


def test_seed_table_shape_and_known_examples():
    assert set(ZIWEI_SEED_TABLE) == {2,3,4,5,6}
    assert all(len(row)==30 for row in ZIWEI_SEED_TABLE.values())
    assert ziwei_seed(6,1).value["紫微"] == "酉"
    assert ziwei_seed(3,5).value["紫微"] == "寅"
    assert ziwei_seed(4,18).value["紫微"] == "申"
    assert ziwei_seed(5,29).value["紫微"] == "午"


def test_raw_ambiguity_is_blocked():
    try: ziwei_seed(3,5,profile=RAW_PROFILE_ID)
    except RuntimeError: pass
    else: raise AssertionError("ambiguous raw profile must be blocked")


def test_tianfu_relation_involution_and_examples():
    assert tianfu_from_ziwei("丑").value["天府"] == "卯"
    assert tianfu_from_ziwei("寅").value["天府"] == "寅"
    assert tianfu_from_ziwei("申").value["天府"] == "申"
    for a,b in TIANFU_FROM_ZIWEI.items():
        assert TIANFU_FROM_ZIWEI[b] == a


def test_fourteen_stars_chain():
    r=fourteen_main_stars("卯").value
    s=r["stars"]
    assert len(s)==14
    assert s["紫微"]=="卯" and s["天機"]=="寅" and s["太陽"]=="子"
    assert r["tianfu_branch"]=="丑"
    assert s["天府"]=="丑" and s["太陰"]=="寅" and s["破軍"]=="亥"


def test_integrated_seed_to_stars():
    r=main_stars_from_bureau_day(6,1).value
    assert r["seed"]["紫微"]=="酉"
    assert r["tianfu_branch"]=="未"
    assert len(r["stars"])==14


def _dataset():
    obs=tuple(Observation(str(i), f"2026-01-{i:02d}T00:00:00+07:00", (float(i),float(i+10))) for i in range(1,7))
    return Dataset("D1","UNORDERED_NUMBER_SET",obs,"fixture",temporal_spacing="REGULAR",number_space=NumberSpace(1,30,True,True,2))


def test_dataset_fingerprint_stable_and_sensitive():
    d=_dataset(); a=dataset_fingerprint(d); b=dataset_fingerprint(d)
    assert a==b and len(a)==64
    obs=list(d.observations); obs[-1]=Observation("6","2026-01-06T00:00:00+07:00",(6.0,17.0))
    d2=Dataset("D1","UNORDERED_NUMBER_SET",tuple(obs),"fixture",temporal_spacing="REGULAR",number_space=d.number_space)
    assert dataset_fingerprint(d2)!=a


def test_split_manifest_is_chronology_safe_and_hashed():
    d=_dataset(); splits=rolling_origin_splits(len(d.observations),min_train_size=3,horizon=1)
    m=split_manifest(d,splits)
    assert len(m["manifest_sha256"])==64
    assert m["folds"][0]["train_ids"]==["1","2","3"]
    assert m["folds"][0]["test_ids"]==["4"]


def test_feature_definition_validation():
    f=FeatureDefinition("F","1","PAST_ONLY","COMPUTATIONAL_FACT","unit","desc"); f.validate()
    try: FeatureDefinition("F","1","BAD","COMPUTATIONAL_FACT","unit","desc").validate()
    except ValueError: pass
    else: raise AssertionError("invalid leakage class must fail")


def test_set_metrics():
    m=set_metrics([1,2,3],[2,3,4])
    assert m["overlap_count"]==2 and abs(m["jaccard"]-0.5)<1e-12 and not m["exact_match"]


def test_ranked_candidate_metrics():
    m=ranked_candidate_metrics([[1,2],[3,4],[2,5]],[3,4],top_k=3)
    assert m["exact_hit"] and m["exact_hit_rank"]==2 and m["reciprocal_rank"]==0.5


def test_random_baseline_reproducible_and_valid():
    a=uniform_random_candidate_sets(1,10,3,n=5,seed=42)
    b=uniform_random_candidate_sets(1,10,3,n=5,seed=42)
    assert a==b
    assert all(len(x)==3 and len(set(x))==3 and tuple(sorted(x))==x for x in a)
