//! Bank identifiers adapted from the MIT-licensed persian-tools 0.0.11 table.
//!
//! See docs/reference-data.md and the MIT notices in licenses/.

use super::bank::{Bank, BankStatus};

macro_rules! bank {
    ($id:literal, $en:literal, $fa:literal, $iin:expr, $iban:expr) => {
        bank!($id, $en, $fa, $iin, $iban, BankStatus::Active)
    };
    ($id:literal, $en:literal, $fa:literal, $iin:expr, $iban:expr, $status:expr) => {
        Bank {
            id: $id,
            english_name: $en,
            persian_name: $fa,
            status: $status,
            card_iins: &$iin,
            iban_codes: &$iban,
        }
    };
}

const SEPAH_TRANSFER: BankStatus = BankStatus::Historical {
    successor: Some("sepah"),
};
const MELLI_TRANSFER: BankStatus = BankStatus::Historical {
    successor: Some("melli"),
};
const DISSOLVED: BankStatus = BankStatus::Historical { successor: None };

pub(super) const BANKS: &[Bank] = &[
    bank!(
        "central-bank",
        "Central Bank of Iran",
        "بانک مرکزی جمهوری اسلامی ایران",
        ["636795", "636797"],
        ["010"]
    ),
    bank!(
        "industry-and-mine",
        "Bank of Industry and Mine",
        "بانک صنعت و معدن",
        ["627961"],
        ["011"]
    ),
    bank!(
        "mellat",
        "Bank Mellat",
        "بانک ملت",
        ["610433", "991975"],
        ["012"]
    ),
    bank!(
        "refah",
        "Bank Refah Kargaran",
        "بانک رفاه کارگران",
        ["589463"],
        ["013"]
    ),
    bank!("maskan", "Bank Maskan", "بانک مسکن", ["628023"], ["014"]),
    bank!("sepah", "Bank Sepah", "بانک سپه", ["589210"], ["015"]),
    bank!(
        "keshavarzi",
        "Bank Keshavarzi",
        "بانک کشاورزی",
        ["603770", "639217"],
        ["016"]
    ),
    bank!(
        "melli",
        "Bank Melli Iran",
        "بانک ملی ایران",
        ["170019", "603799"],
        ["017"]
    ),
    bank!(
        "tejarat",
        "Bank Tejarat",
        "بانک تجارت",
        ["585983", "627353"],
        ["018"]
    ),
    bank!(
        "saderat",
        "Bank Saderat Iran",
        "بانک صادرات ایران",
        ["603769", "903769"],
        ["019"]
    ),
    bank!(
        "export-development",
        "Export Development Bank of Iran",
        "بانک توسعه صادرات ایران",
        ["207177", "627648"],
        ["020"]
    ),
    bank!(
        "post-bank",
        "Post Bank of Iran",
        "پست بانک ایران",
        ["627760"],
        ["021"]
    ),
    bank!(
        "cooperative-development",
        "Cooperative Development Bank",
        "بانک توسعه تعاون",
        ["502908"],
        ["022"]
    ),
    bank!(
        "tosee",
        "Tosee Credit Institution",
        "مؤسسه اعتباری توسعه",
        ["628157"],
        ["051"],
        DISSOLVED
    ),
    bank!(
        "ghavamin",
        "Ghavamin Bank",
        "بانک قوامین",
        ["639599"],
        ["052"],
        SEPAH_TRANSFER
    ),
    bank!(
        "karafarin",
        "Karafarin Bank",
        "بانک کارآفرین",
        ["502910", "627488"],
        ["053"]
    ),
    bank!(
        "parsian",
        "Parsian Bank",
        "بانک پارسیان",
        ["622106", "627884"],
        ["054"]
    ),
    bank!(
        "eghtesad-novin",
        "Eghtesad Novin Bank",
        "بانک اقتصاد نوین",
        ["627412"],
        ["055"]
    ),
    bank!("saman", "Saman Bank", "بانک سامان", ["621986"], ["056"]),
    bank!(
        "pasargad",
        "Bank Pasargad",
        "بانک پاسارگاد",
        ["502229", "639347"],
        ["057"]
    ),
    bank!(
        "sarmayeh",
        "Sarmayeh Bank",
        "بانک سرمایه",
        ["639607"],
        ["058"]
    ),
    bank!("sina", "Sina Bank", "بانک سینا", ["639346"], ["059"]),
    bank!(
        "mehr-iran",
        "Mehr Iran Bank",
        "بانک قرض‌الحسنه مهر ایران",
        ["606373"],
        ["060", "090"]
    ),
    bank!(
        "shahr",
        "Shahr Bank",
        "بانک شهر",
        ["502806", "504706"],
        ["061"]
    ),
    bank!(
        "ayandeh",
        "Ayandeh Bank",
        "بانک آینده",
        ["636214"],
        ["062"],
        MELLI_TRANSFER
    ),
    bank!(
        "ansar",
        "Ansar Bank",
        "بانک انصار",
        ["627381"],
        ["063"],
        SEPAH_TRANSFER
    ),
    bank!(
        "tourism",
        "Tourism Bank",
        "بانک گردشگری",
        ["505416", "505426"],
        ["064"]
    ),
    bank!(
        "hekmat-iranian",
        "Hekmat Iranian Bank",
        "بانک حکمت ایرانیان",
        ["636949"],
        ["065"],
        SEPAH_TRANSFER
    ),
    bank!("dey", "Dey Bank", "بانک دی", ["502938"], ["066"]),
    bank!(
        "iran-zamin",
        "Iran Zamin Bank",
        "بانک ایران زمین",
        ["505785"],
        ["069"]
    ),
    bank!(
        "resalat",
        "Resalat Bank",
        "بانک قرض‌الحسنه رسالت",
        ["504172"],
        ["070"]
    ),
    bank!(
        "kosar",
        "Kosar Credit Institution",
        "مؤسسه اعتباری کوثر",
        ["505801"],
        ["073"],
        SEPAH_TRANSFER
    ),
    bank!(
        "melal",
        "Melal Credit Institution",
        "مؤسسه اعتباری ملل",
        ["606256"],
        ["075"]
    ),
    bank!(
        "middle-east",
        "Middle East Bank",
        "بانک خاورمیانه",
        ["585949"],
        ["078"]
    ),
    bank!(
        "mehr-eqtesad",
        "Mehr Eqtesad Bank",
        "بانک مهر اقتصاد",
        ["639370"],
        ["079"],
        SEPAH_TRANSFER
    ),
    bank!(
        "noor",
        "Noor Credit Institution",
        "مؤسسه اعتباری نور",
        ["507677"],
        ["080"],
        MELLI_TRANSFER
    ),
    bank!(
        "iran-venezuela",
        "Iran–Venezuela Bi-National Bank",
        "بانک مشترک ایران و ونزوئلا",
        [],
        ["095"]
    ),
];
