#[derive(Clone, Eq, PartialEq)]
#[cfg_attr(not(feature = "redact-generated-debug"), derive(Debug))]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
pub struct PaymentIntentPaymentMethodOptions {
    pub acss_debit: Option<stripe_shared::PaymentIntentPaymentMethodOptionsAcssDebit>,
    pub affirm: Option<stripe_shared::PaymentMethodOptionsAffirm>,
    pub afterpay_clearpay: Option<stripe_shared::PaymentMethodOptionsAfterpayClearpay>,
    pub alipay: Option<stripe_shared::PaymentMethodOptionsAlipay>,
    pub alma: Option<stripe_shared::PaymentMethodOptionsAlma>,
    pub amazon_pay: Option<stripe_shared::PaymentMethodOptionsAmazonPay>,
    pub au_becs_debit: Option<stripe_shared::PaymentIntentPaymentMethodOptionsAuBecsDebit>,
    pub bacs_debit: Option<stripe_shared::PaymentIntentPaymentMethodOptionsBacsDebit>,
    pub bancontact: Option<stripe_shared::PaymentMethodOptionsBancontact>,
    pub billie: Option<stripe_shared::PaymentMethodOptionsBillie>,
    pub bizum: Option<stripe_shared::PaymentMethodOptionsBizum>,
    pub blik: Option<stripe_shared::PaymentIntentPaymentMethodOptionsBlik>,
    pub boleto: Option<stripe_shared::PaymentMethodOptionsBoleto>,
    pub card: Option<stripe_shared::PaymentIntentPaymentMethodOptionsCard>,
    pub card_present: Option<stripe_shared::PaymentMethodOptionsCardPresent>,
    pub cashapp: Option<stripe_shared::PaymentMethodOptionsCashapp>,
    pub crypto: Option<stripe_shared::PaymentMethodOptionsCrypto>,
    pub customer_balance: Option<stripe_shared::PaymentMethodOptionsCustomerBalance>,
    pub eps: Option<stripe_shared::PaymentIntentPaymentMethodOptionsEps>,
    pub fpx: Option<stripe_shared::PaymentMethodOptionsFpx>,
    pub giropay: Option<stripe_shared::PaymentMethodOptionsGiropay>,
    pub grabpay: Option<stripe_shared::PaymentMethodOptionsGrabpay>,
    pub ideal: Option<stripe_shared::PaymentMethodOptionsIdeal>,
    pub interac_present: Option<stripe_shared::PaymentMethodOptionsInteracPresent>,
    pub kakao_pay:
        Option<stripe_shared::PaymentFlowsPrivatePaymentMethodsKakaoPayPaymentMethodOptions>,
    pub klarna: Option<stripe_shared::PaymentMethodOptionsKlarna>,
    pub konbini: Option<stripe_shared::PaymentMethodOptionsKonbini>,
    pub kr_card: Option<stripe_shared::PaymentMethodOptionsKrCard>,
    pub link: Option<stripe_shared::PaymentIntentPaymentMethodOptionsLink>,
    pub mb_way: Option<stripe_shared::PaymentMethodOptionsMbWay>,
    pub mobilepay: Option<stripe_shared::PaymentIntentPaymentMethodOptionsMobilepay>,
    pub multibanco: Option<stripe_shared::PaymentMethodOptionsMultibanco>,
    pub naver_pay:
        Option<stripe_shared::PaymentFlowsPrivatePaymentMethodsNaverPayPaymentMethodOptions>,
    pub nz_bank_account: Option<stripe_shared::PaymentIntentPaymentMethodOptionsNzBankAccount>,
    pub oxxo: Option<stripe_shared::PaymentMethodOptionsOxxo>,
    pub p24: Option<stripe_shared::PaymentMethodOptionsP24>,
    pub pay_by_bank: Option<stripe_shared::PaymentMethodOptionsPayByBank>,
    pub payco: Option<stripe_shared::PaymentFlowsPrivatePaymentMethodsPaycoPaymentMethodOptions>,
    pub paynow: Option<stripe_shared::PaymentMethodOptionsPaynow>,
    pub paypal: Option<stripe_shared::PaymentMethodOptionsPaypal>,
    pub paypay: Option<stripe_shared::PaymentMethodOptionsPaypay>,
    pub payto: Option<stripe_shared::PaymentIntentPaymentMethodOptionsPayto>,
    pub pix: Option<stripe_shared::PaymentMethodOptionsPix>,
    pub promptpay: Option<stripe_shared::PaymentMethodOptionsPromptpay>,
    pub revolut_pay: Option<stripe_shared::PaymentMethodOptionsRevolutPay>,
    pub samsung_pay:
        Option<stripe_shared::PaymentFlowsPrivatePaymentMethodsSamsungPayPaymentMethodOptions>,
    pub satispay: Option<stripe_shared::PaymentMethodOptionsSatispay>,
    pub scalapay: Option<stripe_shared::PaymentMethodOptionsScalapay>,
    pub sepa_debit: Option<stripe_shared::PaymentIntentPaymentMethodOptionsSepaDebit>,
    pub sequra: Option<stripe_shared::PaymentMethodOptionsSequra>,
    pub sofort: Option<stripe_shared::PaymentMethodOptionsSofort>,
    pub sunbit: Option<stripe_shared::PaymentMethodOptionsSunbit>,
    pub swish: Option<stripe_shared::PaymentIntentPaymentMethodOptionsSwish>,
    pub twint: Option<stripe_shared::PaymentMethodOptionsTwint>,
    pub upi: Option<stripe_shared::PaymentMethodOptionsUpi>,
    pub us_bank_account: Option<stripe_shared::PaymentIntentPaymentMethodOptionsUsBankAccount>,
    pub wechat_pay: Option<stripe_shared::PaymentMethodOptionsWechatPay>,
    pub zip: Option<stripe_shared::PaymentMethodOptionsZip>,
}
#[cfg(feature = "redact-generated-debug")]
impl std::fmt::Debug for PaymentIntentPaymentMethodOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.debug_struct("PaymentIntentPaymentMethodOptions").finish_non_exhaustive()
    }
}
#[doc(hidden)]
pub struct PaymentIntentPaymentMethodOptionsBuilder {
    acss_debit: Option<Option<stripe_shared::PaymentIntentPaymentMethodOptionsAcssDebit>>,
    affirm: Option<Option<stripe_shared::PaymentMethodOptionsAffirm>>,
    afterpay_clearpay: Option<Option<stripe_shared::PaymentMethodOptionsAfterpayClearpay>>,
    alipay: Option<Option<stripe_shared::PaymentMethodOptionsAlipay>>,
    alma: Option<Option<stripe_shared::PaymentMethodOptionsAlma>>,
    amazon_pay: Option<Option<stripe_shared::PaymentMethodOptionsAmazonPay>>,
    au_becs_debit: Option<Option<stripe_shared::PaymentIntentPaymentMethodOptionsAuBecsDebit>>,
    bacs_debit: Option<Option<stripe_shared::PaymentIntentPaymentMethodOptionsBacsDebit>>,
    bancontact: Option<Option<stripe_shared::PaymentMethodOptionsBancontact>>,
    billie: Option<Option<stripe_shared::PaymentMethodOptionsBillie>>,
    bizum: Option<Option<stripe_shared::PaymentMethodOptionsBizum>>,
    blik: Option<Option<stripe_shared::PaymentIntentPaymentMethodOptionsBlik>>,
    boleto: Option<Option<stripe_shared::PaymentMethodOptionsBoleto>>,
    card: Option<Option<stripe_shared::PaymentIntentPaymentMethodOptionsCard>>,
    card_present: Option<Option<stripe_shared::PaymentMethodOptionsCardPresent>>,
    cashapp: Option<Option<stripe_shared::PaymentMethodOptionsCashapp>>,
    crypto: Option<Option<stripe_shared::PaymentMethodOptionsCrypto>>,
    customer_balance: Option<Option<stripe_shared::PaymentMethodOptionsCustomerBalance>>,
    eps: Option<Option<stripe_shared::PaymentIntentPaymentMethodOptionsEps>>,
    fpx: Option<Option<stripe_shared::PaymentMethodOptionsFpx>>,
    giropay: Option<Option<stripe_shared::PaymentMethodOptionsGiropay>>,
    grabpay: Option<Option<stripe_shared::PaymentMethodOptionsGrabpay>>,
    ideal: Option<Option<stripe_shared::PaymentMethodOptionsIdeal>>,
    interac_present: Option<Option<stripe_shared::PaymentMethodOptionsInteracPresent>>,
    kakao_pay: Option<
        Option<stripe_shared::PaymentFlowsPrivatePaymentMethodsKakaoPayPaymentMethodOptions>,
    >,
    klarna: Option<Option<stripe_shared::PaymentMethodOptionsKlarna>>,
    konbini: Option<Option<stripe_shared::PaymentMethodOptionsKonbini>>,
    kr_card: Option<Option<stripe_shared::PaymentMethodOptionsKrCard>>,
    link: Option<Option<stripe_shared::PaymentIntentPaymentMethodOptionsLink>>,
    mb_way: Option<Option<stripe_shared::PaymentMethodOptionsMbWay>>,
    mobilepay: Option<Option<stripe_shared::PaymentIntentPaymentMethodOptionsMobilepay>>,
    multibanco: Option<Option<stripe_shared::PaymentMethodOptionsMultibanco>>,
    naver_pay: Option<
        Option<stripe_shared::PaymentFlowsPrivatePaymentMethodsNaverPayPaymentMethodOptions>,
    >,
    nz_bank_account: Option<Option<stripe_shared::PaymentIntentPaymentMethodOptionsNzBankAccount>>,
    oxxo: Option<Option<stripe_shared::PaymentMethodOptionsOxxo>>,
    p24: Option<Option<stripe_shared::PaymentMethodOptionsP24>>,
    pay_by_bank: Option<Option<stripe_shared::PaymentMethodOptionsPayByBank>>,
    payco:
        Option<Option<stripe_shared::PaymentFlowsPrivatePaymentMethodsPaycoPaymentMethodOptions>>,
    paynow: Option<Option<stripe_shared::PaymentMethodOptionsPaynow>>,
    paypal: Option<Option<stripe_shared::PaymentMethodOptionsPaypal>>,
    paypay: Option<Option<stripe_shared::PaymentMethodOptionsPaypay>>,
    payto: Option<Option<stripe_shared::PaymentIntentPaymentMethodOptionsPayto>>,
    pix: Option<Option<stripe_shared::PaymentMethodOptionsPix>>,
    promptpay: Option<Option<stripe_shared::PaymentMethodOptionsPromptpay>>,
    revolut_pay: Option<Option<stripe_shared::PaymentMethodOptionsRevolutPay>>,
    samsung_pay: Option<
        Option<stripe_shared::PaymentFlowsPrivatePaymentMethodsSamsungPayPaymentMethodOptions>,
    >,
    satispay: Option<Option<stripe_shared::PaymentMethodOptionsSatispay>>,
    scalapay: Option<Option<stripe_shared::PaymentMethodOptionsScalapay>>,
    sepa_debit: Option<Option<stripe_shared::PaymentIntentPaymentMethodOptionsSepaDebit>>,
    sequra: Option<Option<stripe_shared::PaymentMethodOptionsSequra>>,
    sofort: Option<Option<stripe_shared::PaymentMethodOptionsSofort>>,
    sunbit: Option<Option<stripe_shared::PaymentMethodOptionsSunbit>>,
    swish: Option<Option<stripe_shared::PaymentIntentPaymentMethodOptionsSwish>>,
    twint: Option<Option<stripe_shared::PaymentMethodOptionsTwint>>,
    upi: Option<Option<stripe_shared::PaymentMethodOptionsUpi>>,
    us_bank_account: Option<Option<stripe_shared::PaymentIntentPaymentMethodOptionsUsBankAccount>>,
    wechat_pay: Option<Option<stripe_shared::PaymentMethodOptionsWechatPay>>,
    zip: Option<Option<stripe_shared::PaymentMethodOptionsZip>>,
}

#[allow(
    unused_variables,
    irrefutable_let_patterns,
    clippy::let_unit_value,
    clippy::match_single_binding,
    clippy::single_match
)]
const _: () = {
    use miniserde::de::{Map, Visitor};
    use miniserde::json::Value;
    use miniserde::{Deserialize, Result, make_place};
    use stripe_types::miniserde_helpers::FromValueOpt;
    use stripe_types::{MapBuilder, ObjectDeser};

    make_place!(Place);

    impl Deserialize for PaymentIntentPaymentMethodOptions {
        fn begin(out: &mut Option<Self>) -> &mut dyn Visitor {
            Place::new(out)
        }
    }

    struct Builder<'a> {
        out: &'a mut Option<PaymentIntentPaymentMethodOptions>,
        builder: PaymentIntentPaymentMethodOptionsBuilder,
    }

    impl Visitor for Place<PaymentIntentPaymentMethodOptions> {
        fn map(&mut self) -> Result<Box<dyn Map + '_>> {
            Ok(Box::new(Builder {
                out: &mut self.out,
                builder: PaymentIntentPaymentMethodOptionsBuilder::deser_default(),
            }))
        }
    }

    impl MapBuilder for PaymentIntentPaymentMethodOptionsBuilder {
        type Out = PaymentIntentPaymentMethodOptions;
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            Ok(match k {
                "acss_debit" => Deserialize::begin(&mut self.acss_debit),
                "affirm" => Deserialize::begin(&mut self.affirm),
                "afterpay_clearpay" => Deserialize::begin(&mut self.afterpay_clearpay),
                "alipay" => Deserialize::begin(&mut self.alipay),
                "alma" => Deserialize::begin(&mut self.alma),
                "amazon_pay" => Deserialize::begin(&mut self.amazon_pay),
                "au_becs_debit" => Deserialize::begin(&mut self.au_becs_debit),
                "bacs_debit" => Deserialize::begin(&mut self.bacs_debit),
                "bancontact" => Deserialize::begin(&mut self.bancontact),
                "billie" => Deserialize::begin(&mut self.billie),
                "bizum" => Deserialize::begin(&mut self.bizum),
                "blik" => Deserialize::begin(&mut self.blik),
                "boleto" => Deserialize::begin(&mut self.boleto),
                "card" => Deserialize::begin(&mut self.card),
                "card_present" => Deserialize::begin(&mut self.card_present),
                "cashapp" => Deserialize::begin(&mut self.cashapp),
                "crypto" => Deserialize::begin(&mut self.crypto),
                "customer_balance" => Deserialize::begin(&mut self.customer_balance),
                "eps" => Deserialize::begin(&mut self.eps),
                "fpx" => Deserialize::begin(&mut self.fpx),
                "giropay" => Deserialize::begin(&mut self.giropay),
                "grabpay" => Deserialize::begin(&mut self.grabpay),
                "ideal" => Deserialize::begin(&mut self.ideal),
                "interac_present" => Deserialize::begin(&mut self.interac_present),
                "kakao_pay" => Deserialize::begin(&mut self.kakao_pay),
                "klarna" => Deserialize::begin(&mut self.klarna),
                "konbini" => Deserialize::begin(&mut self.konbini),
                "kr_card" => Deserialize::begin(&mut self.kr_card),
                "link" => Deserialize::begin(&mut self.link),
                "mb_way" => Deserialize::begin(&mut self.mb_way),
                "mobilepay" => Deserialize::begin(&mut self.mobilepay),
                "multibanco" => Deserialize::begin(&mut self.multibanco),
                "naver_pay" => Deserialize::begin(&mut self.naver_pay),
                "nz_bank_account" => Deserialize::begin(&mut self.nz_bank_account),
                "oxxo" => Deserialize::begin(&mut self.oxxo),
                "p24" => Deserialize::begin(&mut self.p24),
                "pay_by_bank" => Deserialize::begin(&mut self.pay_by_bank),
                "payco" => Deserialize::begin(&mut self.payco),
                "paynow" => Deserialize::begin(&mut self.paynow),
                "paypal" => Deserialize::begin(&mut self.paypal),
                "paypay" => Deserialize::begin(&mut self.paypay),
                "payto" => Deserialize::begin(&mut self.payto),
                "pix" => Deserialize::begin(&mut self.pix),
                "promptpay" => Deserialize::begin(&mut self.promptpay),
                "revolut_pay" => Deserialize::begin(&mut self.revolut_pay),
                "samsung_pay" => Deserialize::begin(&mut self.samsung_pay),
                "satispay" => Deserialize::begin(&mut self.satispay),
                "scalapay" => Deserialize::begin(&mut self.scalapay),
                "sepa_debit" => Deserialize::begin(&mut self.sepa_debit),
                "sequra" => Deserialize::begin(&mut self.sequra),
                "sofort" => Deserialize::begin(&mut self.sofort),
                "sunbit" => Deserialize::begin(&mut self.sunbit),
                "swish" => Deserialize::begin(&mut self.swish),
                "twint" => Deserialize::begin(&mut self.twint),
                "upi" => Deserialize::begin(&mut self.upi),
                "us_bank_account" => Deserialize::begin(&mut self.us_bank_account),
                "wechat_pay" => Deserialize::begin(&mut self.wechat_pay),
                "zip" => Deserialize::begin(&mut self.zip),
                _ => <dyn Visitor>::ignore(),
            })
        }

        fn deser_default() -> Self {
            Self {
                acss_debit: Some(None),
                affirm: Some(None),
                afterpay_clearpay: Some(None),
                alipay: Some(None),
                alma: Some(None),
                amazon_pay: Some(None),
                au_becs_debit: Some(None),
                bacs_debit: Some(None),
                bancontact: Some(None),
                billie: Some(None),
                bizum: Some(None),
                blik: Some(None),
                boleto: Some(None),
                card: Some(None),
                card_present: Some(None),
                cashapp: Some(None),
                crypto: Some(None),
                customer_balance: Some(None),
                eps: Some(None),
                fpx: Some(None),
                giropay: Some(None),
                grabpay: Some(None),
                ideal: Some(None),
                interac_present: Some(None),
                kakao_pay: Some(None),
                klarna: Some(None),
                konbini: Some(None),
                kr_card: Some(None),
                link: Some(None),
                mb_way: Some(None),
                mobilepay: Some(None),
                multibanco: Some(None),
                naver_pay: Some(None),
                nz_bank_account: Some(None),
                oxxo: Some(None),
                p24: Some(None),
                pay_by_bank: Some(None),
                payco: Some(None),
                paynow: Some(None),
                paypal: Some(None),
                paypay: Some(None),
                payto: Some(None),
                pix: Some(None),
                promptpay: Some(None),
                revolut_pay: Some(None),
                samsung_pay: Some(None),
                satispay: Some(None),
                scalapay: Some(None),
                sepa_debit: Some(None),
                sequra: Some(None),
                sofort: Some(None),
                sunbit: Some(None),
                swish: Some(None),
                twint: Some(None),
                upi: Some(None),
                us_bank_account: Some(None),
                wechat_pay: Some(None),
                zip: Some(None),
            }
        }

        fn take_out(&mut self) -> Option<Self::Out> {
            match core::mem::replace(self, Self::deser_default()) {
                Self {
                    acss_debit: Some(acss_debit),
                    affirm: Some(affirm),
                    afterpay_clearpay: Some(afterpay_clearpay),
                    alipay: Some(alipay),
                    alma: Some(alma),
                    amazon_pay: Some(amazon_pay),
                    au_becs_debit: Some(au_becs_debit),
                    bacs_debit: Some(bacs_debit),
                    bancontact: Some(bancontact),
                    billie: Some(billie),
                    bizum: Some(bizum),
                    blik: Some(blik),
                    boleto: Some(boleto),
                    card: Some(card),
                    card_present: Some(card_present),
                    cashapp: Some(cashapp),
                    crypto: Some(crypto),
                    customer_balance: Some(customer_balance),
                    eps: Some(eps),
                    fpx: Some(fpx),
                    giropay: Some(giropay),
                    grabpay: Some(grabpay),
                    ideal: Some(ideal),
                    interac_present: Some(interac_present),
                    kakao_pay: Some(kakao_pay),
                    klarna: Some(klarna),
                    konbini: Some(konbini),
                    kr_card: Some(kr_card),
                    link: Some(link),
                    mb_way: Some(mb_way),
                    mobilepay: Some(mobilepay),
                    multibanco: Some(multibanco),
                    naver_pay: Some(naver_pay),
                    nz_bank_account: Some(nz_bank_account),
                    oxxo: Some(oxxo),
                    p24: Some(p24),
                    pay_by_bank: Some(pay_by_bank),
                    payco: Some(payco),
                    paynow: Some(paynow),
                    paypal: Some(paypal),
                    paypay: Some(paypay),
                    payto: Some(payto),
                    pix: Some(pix),
                    promptpay: Some(promptpay),
                    revolut_pay: Some(revolut_pay),
                    samsung_pay: Some(samsung_pay),
                    satispay: Some(satispay),
                    scalapay: Some(scalapay),
                    sepa_debit: Some(sepa_debit),
                    sequra: Some(sequra),
                    sofort: Some(sofort),
                    sunbit: Some(sunbit),
                    swish: Some(swish),
                    twint: Some(twint),
                    upi: Some(upi),
                    us_bank_account: Some(us_bank_account),
                    wechat_pay: Some(wechat_pay),
                    zip: Some(zip),
                } => Some(Self::Out {
                    acss_debit,
                    affirm,
                    afterpay_clearpay,
                    alipay,
                    alma,
                    amazon_pay,
                    au_becs_debit,
                    bacs_debit,
                    bancontact,
                    billie,
                    bizum,
                    blik,
                    boleto,
                    card,
                    card_present,
                    cashapp,
                    crypto,
                    customer_balance,
                    eps,
                    fpx,
                    giropay,
                    grabpay,
                    ideal,
                    interac_present,
                    kakao_pay,
                    klarna,
                    konbini,
                    kr_card,
                    link,
                    mb_way,
                    mobilepay,
                    multibanco,
                    naver_pay,
                    nz_bank_account,
                    oxxo,
                    p24,
                    pay_by_bank,
                    payco,
                    paynow,
                    paypal,
                    paypay,
                    payto,
                    pix,
                    promptpay,
                    revolut_pay,
                    samsung_pay,
                    satispay,
                    scalapay,
                    sepa_debit,
                    sequra,
                    sofort,
                    sunbit,
                    swish,
                    twint,
                    upi,
                    us_bank_account,
                    wechat_pay,
                    zip,
                }),
                builder => {
                    *self = builder;
                    None
                }
            }
        }
    }

    impl Map for Builder<'_> {
        fn key(&mut self, k: &str) -> Result<&mut dyn Visitor> {
            self.builder.key(k)
        }

        fn finish(&mut self) -> Result<()> {
            *self.out = Some(self.builder.take_out().ok_or(miniserde::Error)?);
            Ok(())
        }
    }

    impl ObjectDeser for PaymentIntentPaymentMethodOptions {
        type Builder = PaymentIntentPaymentMethodOptionsBuilder;
    }

    impl FromValueOpt for PaymentIntentPaymentMethodOptions {
        fn from_value(v: Value) -> Option<Self> {
            let Value::Object(obj) = v else {
                return None;
            };
            let mut b = PaymentIntentPaymentMethodOptionsBuilder::deser_default();
            for (k, v) in obj {
                match k.as_str() {
                    "acss_debit" => b.acss_debit = FromValueOpt::from_value(v),
                    "affirm" => b.affirm = FromValueOpt::from_value(v),
                    "afterpay_clearpay" => b.afterpay_clearpay = FromValueOpt::from_value(v),
                    "alipay" => b.alipay = FromValueOpt::from_value(v),
                    "alma" => b.alma = FromValueOpt::from_value(v),
                    "amazon_pay" => b.amazon_pay = FromValueOpt::from_value(v),
                    "au_becs_debit" => b.au_becs_debit = FromValueOpt::from_value(v),
                    "bacs_debit" => b.bacs_debit = FromValueOpt::from_value(v),
                    "bancontact" => b.bancontact = FromValueOpt::from_value(v),
                    "billie" => b.billie = FromValueOpt::from_value(v),
                    "bizum" => b.bizum = FromValueOpt::from_value(v),
                    "blik" => b.blik = FromValueOpt::from_value(v),
                    "boleto" => b.boleto = FromValueOpt::from_value(v),
                    "card" => b.card = FromValueOpt::from_value(v),
                    "card_present" => b.card_present = FromValueOpt::from_value(v),
                    "cashapp" => b.cashapp = FromValueOpt::from_value(v),
                    "crypto" => b.crypto = FromValueOpt::from_value(v),
                    "customer_balance" => b.customer_balance = FromValueOpt::from_value(v),
                    "eps" => b.eps = FromValueOpt::from_value(v),
                    "fpx" => b.fpx = FromValueOpt::from_value(v),
                    "giropay" => b.giropay = FromValueOpt::from_value(v),
                    "grabpay" => b.grabpay = FromValueOpt::from_value(v),
                    "ideal" => b.ideal = FromValueOpt::from_value(v),
                    "interac_present" => b.interac_present = FromValueOpt::from_value(v),
                    "kakao_pay" => b.kakao_pay = FromValueOpt::from_value(v),
                    "klarna" => b.klarna = FromValueOpt::from_value(v),
                    "konbini" => b.konbini = FromValueOpt::from_value(v),
                    "kr_card" => b.kr_card = FromValueOpt::from_value(v),
                    "link" => b.link = FromValueOpt::from_value(v),
                    "mb_way" => b.mb_way = FromValueOpt::from_value(v),
                    "mobilepay" => b.mobilepay = FromValueOpt::from_value(v),
                    "multibanco" => b.multibanco = FromValueOpt::from_value(v),
                    "naver_pay" => b.naver_pay = FromValueOpt::from_value(v),
                    "nz_bank_account" => b.nz_bank_account = FromValueOpt::from_value(v),
                    "oxxo" => b.oxxo = FromValueOpt::from_value(v),
                    "p24" => b.p24 = FromValueOpt::from_value(v),
                    "pay_by_bank" => b.pay_by_bank = FromValueOpt::from_value(v),
                    "payco" => b.payco = FromValueOpt::from_value(v),
                    "paynow" => b.paynow = FromValueOpt::from_value(v),
                    "paypal" => b.paypal = FromValueOpt::from_value(v),
                    "paypay" => b.paypay = FromValueOpt::from_value(v),
                    "payto" => b.payto = FromValueOpt::from_value(v),
                    "pix" => b.pix = FromValueOpt::from_value(v),
                    "promptpay" => b.promptpay = FromValueOpt::from_value(v),
                    "revolut_pay" => b.revolut_pay = FromValueOpt::from_value(v),
                    "samsung_pay" => b.samsung_pay = FromValueOpt::from_value(v),
                    "satispay" => b.satispay = FromValueOpt::from_value(v),
                    "scalapay" => b.scalapay = FromValueOpt::from_value(v),
                    "sepa_debit" => b.sepa_debit = FromValueOpt::from_value(v),
                    "sequra" => b.sequra = FromValueOpt::from_value(v),
                    "sofort" => b.sofort = FromValueOpt::from_value(v),
                    "sunbit" => b.sunbit = FromValueOpt::from_value(v),
                    "swish" => b.swish = FromValueOpt::from_value(v),
                    "twint" => b.twint = FromValueOpt::from_value(v),
                    "upi" => b.upi = FromValueOpt::from_value(v),
                    "us_bank_account" => b.us_bank_account = FromValueOpt::from_value(v),
                    "wechat_pay" => b.wechat_pay = FromValueOpt::from_value(v),
                    "zip" => b.zip = FromValueOpt::from_value(v),
                    _ => {}
                }
            }
            b.take_out()
        }
    }
};
