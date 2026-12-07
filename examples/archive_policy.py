"""Finite authorization model for fictional municipal archive records."""
from itertools import product


def allowed(role, clearance, action, same_team, active):
    if not active or role not in {"visitor","curator","officer"}:
        return False
    if clearance not in {"public","team","sealed"}:
        return False
    if action == "read":
        if clearance == "public":
            return True
        return same_team and (role == "officer" or (role == "curator" and clearance == "team"))
    if action == "edit":
        return same_team and role == "curator" and clearance in {"public","team"}
    if action == "review":
        return same_team and role == "officer"
    return False


# Written as a baseline policy table rather than using decision control flow.
ACTIVE_SAME = (
    ("r","-","-"),   # visitor
    ("re","re","-"), # curator
    ("rv","rv","rv"),# officer
    ("-","-","-"),   # unknown
)


def check():
    rs=("visitor","curator","officer","unknown")
    cs=("public","team","sealed","unknown")
    acts={"r":"read","e":"edit","v":"review","?":"unknown"}
    count=0
    for (i,r),(j,c),(label,a),same,active in product(
            enumerate(rs),enumerate(cs),acts.items(),(False,True),(False,True)):
        permitted = "-"
        if active and j < 3:
            permitted = ACTIVE_SAME[i][j] if same else ("r" if j == 0 and i < 3 else "-")
        assert allowed(r,c,a,same,active) == (label in permitted)
        if allowed(r,c,a,same,active) and c == "sealed":
            assert r == "officer" and same and a != "edit"
        count += 1
    assert count == 256
    print("Verified 256 archive authorization decisions.")


if __name__ == "__main__":
    check()
