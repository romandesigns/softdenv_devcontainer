import re
import os
import httpx

ITEM_PATTERN = re.compile(
    r"(Item\s+\d+\.\d+)\s*[-–—]?\s*(.+?)(?=Item\s+\d+\.\d+|$)",
    re.I | re.DOTALL,
)

EIGHT_K_ITEMS = {
    "1.01": "Entry into a Material Definitive Agreement",
    "1.02": "Termination of a Material Definitive Agreement",
    "1.03": "Bankruptcy or Receivership",
    "2.01": "Completion of Acquisition or Disposition of Assets",
    "2.02": "Results of Operations and Financial Condition",
    "2.03": "Creation of a Direct Financial Obligation",
    "2.04": "Triggering Events That Accelerate or Increase a Direct Financial Obligation",
    "2.05": "Costs Associated with Exit or Disposal Activities",
    "2.06": "Material Impairments",
    "3.01": "Notice of Delisting or Failure to Satisfy Listing Standard",
    "3.02": "Unregistered Sales of Equity Securities",
    "3.03": "Material Modification to Rights of Security Holders",
    "4.01": "Changes in Registrant's Certifying Accountant",
    "4.02": "Non-Reliance on Previously Issued Financial Statements",
    "5.01": "Changes in Control of Registrant",
    "5.02": "Departure/Election of Directors or Officers",
    "5.03": "Amendments to Articles of Incorporation or Bylaws",
    "5.07": "Submission of Matters to a Vote of Security Holders",
    "7.01": "Regulation FD Disclosure",
    "8.01": "Other Events",
    "9.01": "Financial Statements and Exhibits",
}


def extract_8k_items(text: str) -> list[dict]:
    items = []
    for match in ITEM_PATTERN.finditer(text):
        item_num = match.group(1).strip()
        content = match.group(2).strip()[:500]
        num = item_num.replace("Item ", "").replace("ITEM ", "")
        label = EIGHT_K_ITEMS.get(num, "Unknown")
        items.append({
            "item": item_num,
            "number": num,
            "label": label,
            "excerpt": content,
        })
    return items


def summarize_filing(filing_text: str, filing_type: str = "8-K") -> dict:
    text_clean = re.sub(r"\s+", " ", filing_text[:10000])

    items = []
    if filing_type == "8-K":
        items = extract_8k_items(text_clean)

    key_sections = []
    if items:
        for item in items:
            key_sections.append(f"{item['item']} — {item['label']}")

    first_500 = text_clean[:500].strip()

    return {
        "filing_type": filing_type,
        "items": items,
        "key_sections": key_sections,
        "excerpt": first_500,
        "word_count": len(text_clean.split()),
    }
