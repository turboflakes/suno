use crate::widgets::{
    input_field::{InputFieldWidget, Metadata as InputFieldMetadata},
    spinner::Spinner,
};
use image::DynamicImage;
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Direction, Flex, Layout, Position, Rect},
    text::{Line, Span},
    widgets::{
        Block, Cell, Clear, Padding, Paragraph, Row, StatefulWidget, Table, TableState, Widget,
        Wrap,
    },
};
use ratatui_image::{picker::Picker, protocol::StatefulProtocol};
use sp_arithmetic::Perbill;
use subxt::utils::AccountId32;
use suno_actions::{ChainSpecsContext, ConfirmationContext, MetadataContext, ThreadAction};
use suno_config::{FeatureState, SupportedRuntime, CONFIG};
use suno_primitives::{
    call::{Call, CallContext},
    display::to_address_string,
    entry::{Command, Entry, ToDescription, ToMethod},
    proxy::ProxyState,
    session::{CollatorSessionKeys, Keys, Proof},
    staking::Payee,
    AccountDisplay, Chain, Collator, NodeHost, Nominator, Validator,
};
use suno_qrcode::{MetadataState, MetadataWidget, QrCodeWidget, ScannerWidget};
use suno_theme::Theme;
use tokio::sync::mpsc::UnboundedSender;
use unicode_width::UnicodeWidthStr;

type ActiveEra = u32;

#[derive(Clone, PartialEq, Eq)]
struct ValidatorContext {
    era: ActiveEra,
    validator: Validator,
}

#[derive(Clone, PartialEq, Eq)]
struct CollatorContext {
    collator: Collator,
}

#[derive(Clone, PartialEq, Eq)]
struct NominatorContext {
    era: ActiveEra,
    nominator: Nominator,
    /// The targets drafted and not submitted, none when there are no changes
    drafted: Option<Vec<AccountId32>>,
}

struct ProxyContext {
    proxy: ProxyState,
}

struct ChainContext {
    runtime: SupportedRuntime,
}

struct ScanAccountContext {
    /// The command that adds the account, whose address is scanned
    call: Call,
    /// The chain the account is added from, the Asset Hub
    runtime: SupportedRuntime,
}

struct FeaturesContext {
    states: Vec<FeatureState>,
}

struct ThemeMenuContext {
    names: Vec<String>,
    active_name: String,
}

#[derive(Clone, PartialEq, Eq)]
struct MessageContext {
    msg: String,
}

impl MessageContext {
    fn new(msg: impl Into<String>) -> Self {
        Self { msg: msg.into() }
    }
}

#[derive(Default)]
enum Context {
    #[default]
    None,
    ValidatorMenu(Box<ValidatorContext>),
    CollatorMenu(Box<CollatorContext>),
    ChainMenu(Box<ChainContext>),
    NominatorMenu(Box<NominatorContext>),
    ProxyMenu(Box<ProxyContext>),
    ThemeMenu(Box<ThemeMenuContext>),
    Features(Box<FeaturesContext>),
    ScanAccount(Box<ScanAccountContext>),
    Confirmation(Box<ConfirmationContext>),
    Message(MessageContext),
    ChainSpecs(Box<ChainSpecsContext>),
    Metadata(Box<MetadataContext>),
}

impl Context {
    fn mode(&self) -> Mode {
        match self {
            Context::None => Mode::Hidden,
            Context::ValidatorMenu(_) => Mode::Menu,
            Context::CollatorMenu(_) => Mode::Menu,
            Context::ChainMenu(_) => Mode::Menu,
            Context::NominatorMenu(_) => Mode::Menu,
            Context::ProxyMenu(_) => Mode::Menu,
            Context::ThemeMenu(_) => Mode::ThemeMenu,
            Context::Features(_) => Mode::Features,
            Context::ScanAccount(_) => Mode::ScanAccount,
            Context::Confirmation(_) => Mode::Confirmation,
            Context::Message(_) => Mode::Message,
            Context::ChainSpecs(_) => Mode::ChainSpecs,
            Context::Metadata(_) => Mode::Metadata,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Hidden,
    Menu,
    ThemeMenu,
    Features,
    ScanAccount,
    Confirmation,
    Message,
    ChainSpecs,
    Metadata,
}

pub struct ScannerSession {
    _ctrl: UnboundedSender<ThreadAction>,
    frame_protocol: Option<StatefulProtocol>,
}

impl ScannerSession {
    pub fn new(ctrl: UnboundedSender<ThreadAction>) -> Self {
        Self {
            _ctrl: ctrl,
            frame_protocol: None,
        }
    }
}

pub struct Popup {
    context: Context,
    options: Vec<Entry<Call>>,
    table_state: TableState,
    input: InputFieldWidget,
    spinner: Spinner,
    scanner: Option<ScannerSession>,
    picker: Picker,
    masked: bool,
    metadata: Option<MetadataState>,
    theme: Theme,
}

impl Default for Popup {
    fn default() -> Self {
        let picker = Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks());
        Self {
            context: Context::default(),
            options: Vec::new(),
            table_state: TableState::default(),
            input: InputFieldWidget::new(),
            spinner: Spinner::default(),
            scanner: None,
            picker,
            masked: true,
            metadata: None,
            theme: Theme::default(),
        }
    }
}

impl Popup {
    fn on_init(&mut self, context: Context) {
        self.options.clear();
        self.metadata = None;
        self.scanner = None;
        self.table_state.select(None);

        match &context {
            Context::ValidatorMenu(ctx) => self.init_validator_menu(ctx),
            Context::CollatorMenu(ctx) => self.init_collator_menu(ctx),
            Context::ChainMenu(ctx) => self.init_chain_menu(ctx),
            Context::NominatorMenu(ctx) => self.init_nominator_menu(ctx),
            Context::ProxyMenu(ctx) => self.init_proxy_menu(ctx),
            Context::ThemeMenu(ctx) => {
                self.input.reset_as_filter();
                let index = ctx.names.iter().position(|n| n == &ctx.active_name);
                self.table_state.select(index.or(Some(0)));
            }
            Context::Features(_) => {
                self.table_state.select(Some(0));
            }
            // The input of the menu before is not displayed, so it has no cursor
            Context::ScanAccount(_) => self.input.unfocus(),
            Context::Confirmation(ctx) => {
                if !ctx.runtime.is_qrcode_enabled() {
                    self.input.reset_as_password();
                }
            }
            Context::Message(_) => {
                self.spinner.increment();
            }
            Context::ChainSpecs(_) => {}
            Context::Metadata(ctx) => {
                self.metadata = Some(MetadataState::new(&ctx.qr_bytes));
            }
            Context::None => {}
        }

        // Check that only the commands displayed are valid and actionable
        if matches!(
            context,
            Context::ValidatorMenu(_)
                | Context::CollatorMenu(_)
                | Context::ChainMenu(_)
                | Context::NominatorMenu(_)
                | Context::ProxyMenu(_)
        ) {
            let commands = self.options.iter().map(|e| e.command()).collect();
            self.input.set_valid_commands(commands);
        }

        self.context = context;
    }

    fn init_validator_menu(&mut self, ctx: &ValidatorContext) {
        let is_pinned = ctx.validator.origins.is_pinned();
        if !ctx.validator.is_proxy_valid() && !ctx.validator.has_commands_available() && !is_pinned
        {
            return;
        }

        let runtime = ctx
            .validator
            .runtime()
            .asset_hub_runtime()
            .expect("every relay has an AssetHub chain");
        let unit = runtime.token_symbol();
        let decimals = runtime.token_decimals();
        let metadata = InputFieldMetadata::new()
            .with_unit(unit)
            .with_decimals(decimals)
            .with_custom_commands(ctx.validator.commands.clone())
            .with_call_context(CallContext::Validator);
        self.input.reset_as_command(Some(metadata));

        ctx.validator.proxies.iter().for_each(|p| {
            let bond = Call::Bond {
                amount: 0,
                payee: Payee::default(),
                max: Some(ctx.validator.free_balance_extended(4)),
            };
            if p.can_call(&bond) && ctx.validator.is_unknown() {
                self.options.push(Entry::new(Command::Instruction {
                    call: bond,
                    bytes: None,
                }));
            }

            let bond_extra = Call::BondExtra {
                amount: 0,
                max: Some(ctx.validator.free_balance_extended(4)),
            };
            if p.can_call(&bond_extra)
                && ctx.validator.is_active_or_waiting()
                && ctx.validator.free_balance() > 0
            {
                self.push_instruction(bond_extra);
            }

            let unbond = Call::Unbond {
                amount: 0,
                max: Some(ctx.validator.bounded_extended(4)),
            };
            if p.can_call(&unbond)
                && ctx.validator.is_active_or_waiting()
                && ctx.validator.bounded() > 0
            {
                self.push_instruction(unbond);
            }

            let rebond = Call::Rebond {
                amount: 0,
                max: Some(ctx.validator.unlocking_extended(ctx.era, 4)),
            };
            if p.can_call(&rebond)
                && ctx.validator.is_active_or_waiting()
                && ctx.validator.unlocking(ctx.era) > 0
            {
                self.push_instruction(rebond);
            }

            let withdraw = Call::WithdrawUnbonded {
                max: Some(ctx.validator.unlocked_extended(ctx.era, 4)),
            };
            if p.can_call(&withdraw)
                && ctx.validator.is_active_or_waiting()
                && ctx.validator.unlocked(ctx.era) > 0
            {
                self.push_instruction(withdraw);
            }

            let set_payee = Call::SetPayee {
                payee: Payee::default(),
            };
            if p.can_call(&set_payee) && ctx.validator.is_active_or_waiting() {
                self.options.push(Entry::new(Command::Instruction {
                    call: set_payee,
                    bytes: None,
                }));
            }

            let validate = Call::Validate {
                commission: Perbill::from_percent(0),
                blocked: false,
            };
            if p.can_call(&validate) {
                self.options.push(Entry::new(Command::Instruction {
                    call: validate,
                    bytes: None,
                }));
            }

            let chill = Call::Chill;
            if p.can_call(&chill) && ctx.validator.is_active_or_waiting() {
                self.options.push(Entry::new(Command::Instruction {
                    call: chill,
                    bytes: None,
                }));
            }

            let set_keys = Call::SetKeys {
                keys: Keys::default(),
                proof: Proof::default(),
            };
            if p.can_call(&set_keys) {
                self.options.push(Entry::new(Command::Instruction {
                    call: set_keys,
                    bytes: None,
                }));
            }

            let purge_keys = Call::PurgeKeys;
            if p.can_call(&purge_keys)
                && ctx.validator.is_active_or_waiting()
                && ctx.validator.has_keys()
            {
                self.push_instruction(purge_keys);
            }
        });

        ctx.validator.commands.iter().for_each(|c| {
            self.push_instruction(Call::Custom(c.clone()));
        });

        if is_pinned {
            self.push_instruction(Call::RemoveValidator {
                stash: Some(ctx.validator.account.stash()),
            });
        }

        if !self.options.is_empty() {
            self.table_state.select(Some(0));
        }
    }

    fn init_collator_menu(&mut self, ctx: &CollatorContext) {
        let is_pinned = ctx.collator.origin.is_pinned();
        if !ctx.collator.is_proxy_valid() && !ctx.collator.has_commands_available() && !is_pinned {
            return;
        }

        let runtime = ctx.collator.runtime();
        let unit = runtime.token_symbol();
        let decimals = runtime.token_decimals();
        let metadata = InputFieldMetadata::new()
            .with_unit(unit)
            .with_decimals(decimals)
            .with_custom_commands(ctx.collator.commands.clone())
            .with_call_context(CallContext::Collator);
        self.input.reset_as_command(Some(metadata));

        ctx.collator.proxies.iter().for_each(|p| {
            let register_as_candidate = Call::RegisterAsCandidate;
            if p.can_call(&register_as_candidate) && ctx.collator.is_exiting_or_unknown() {
                self.options.push(Entry::new(Command::Instruction {
                    call: register_as_candidate,
                    bytes: None,
                }));
            }

            let leave_intent = Call::LeaveIntent;
            if p.can_call(&leave_intent) && ctx.collator.is_permissionless_or_candidate() {
                self.options.push(Entry::new(Command::Instruction {
                    call: leave_intent,
                    bytes: None,
                }));
            }

            let update_bond = Call::UpdateBond {
                new_deposit: 0,
                current_deposit: Some(ctx.collator.deposit_extended(4)),
                max: Some(ctx.collator.free_balance_extended(4)),
            };
            if p.can_call(&update_bond) && ctx.collator.is_permissionless_or_candidate() {
                self.options.push(Entry::new(Command::Instruction {
                    call: update_bond,
                    bytes: None,
                }));
            }

            let take_candidate_slot = Call::TakeCandidateSlot {
                deposit: 0,
                target: ctx.collator.stash(),
            };
            if p.can_call(&take_candidate_slot) && !ctx.collator.is_invulnerable() {
                self.options.push(Entry::new(Command::Instruction {
                    call: take_candidate_slot,
                    bytes: None,
                }));
            }

            let set_session_keys = Call::SetSessionKeys {
                keys: CollatorSessionKeys::default(),
                proof: Proof::default(),
            };
            if p.can_call(&set_session_keys) {
                self.options.push(Entry::new(Command::Instruction {
                    call: set_session_keys,
                    bytes: None,
                }));
            }

            let purge_session_keys = Call::PurgeSessionKeys;
            if p.can_call(&purge_session_keys) && ctx.collator.has_keys() {
                self.options.push(Entry::new(Command::Instruction {
                    call: purge_session_keys,
                    bytes: None,
                }));
            }
        });

        ctx.collator.commands.iter().for_each(|c| {
            self.push_instruction(Call::Custom(c.clone()));
        });

        if is_pinned {
            self.push_instruction(Call::RemoveCollator {
                stash: Some(ctx.collator.account.stash()),
            });
        }

        if !self.options.is_empty() {
            self.table_state.select(Some(0));
        }
    }

    fn init_nominator_menu(&mut self, ctx: &NominatorContext) {
        let nominator = &ctx.nominator;
        let is_pinned = nominator.origins.is_pinned();
        if nominator.is_proxy_valid() {
            let runtime = nominator.runtime();
            let metadata = InputFieldMetadata::new()
                .with_unit(runtime.token_symbol())
                .with_decimals(runtime.token_decimals())
                .with_call_context(CallContext::Validator);
            self.input.reset_as_command(Some(metadata));
        } else {
            self.input.reset_as_command(None);
        }

        nominator.proxies.iter().for_each(|p| {
            let bond = Call::Bond {
                amount: 0,
                payee: Payee::default(),
                max: Some(nominator.free_balance_extended(4)),
            };
            if p.can_call(&bond) && !nominator.is_bonded() {
                self.push_instruction(bond);
            }

            let bond_extra = Call::BondExtra {
                amount: 0,
                max: Some(nominator.free_balance_extended(4)),
            };
            if p.can_call(&bond_extra) && nominator.is_bonded() && nominator.free_balance() > 0 {
                self.push_instruction(bond_extra);
            }

            let unbond = Call::Unbond {
                amount: 0,
                max: Some(nominator.bounded_extended(4)),
            };
            if p.can_call(&unbond) && nominator.bounded() > 0 {
                self.push_instruction(unbond);
            }

            let rebond = Call::Rebond {
                amount: 0,
                max: Some(nominator.unlocking_extended(ctx.era, 4)),
            };
            if p.can_call(&rebond) && nominator.unlocking(ctx.era) > 0 {
                self.push_instruction(rebond);
            }

            let withdraw = Call::WithdrawUnbonded {
                max: Some(nominator.unlocked_extended(ctx.era, 4)),
            };
            if p.can_call(&withdraw) && nominator.unlocked(ctx.era) > 0 {
                self.push_instruction(withdraw);
            }

            let set_payee = Call::SetPayee {
                payee: Payee::default(),
            };
            if p.can_call(&set_payee) && nominator.is_bonded() {
                self.push_instruction(set_payee);
            }

            let targets = ctx.drafted.clone().unwrap_or_default();
            let has_targets = !targets.is_empty();
            let nominate = Call::Nominate { targets };
            if p.can_call(&nominate) && nominator.is_bonded() && has_targets {
                self.push_instruction(nominate);
            }

            let chill = Call::Chill;
            if p.can_call(&chill) && nominator.is_nominating() {
                self.push_instruction(chill);
            }
        });

        if ctx.drafted.is_some() {
            self.push_instruction(Call::ResetTargets);
        }

        if is_pinned {
            self.push_instruction(Call::RemoveNominator {
                stash: Some(ctx.nominator.stash()),
            });
        }

        if !self.options.is_empty() {
            self.table_state.select(Some(0));
        }
    }

    fn push_instruction(&mut self, call: Call) {
        self.options
            .push(Entry::new(Command::Instruction { call, bytes: None }));
    }

    fn init_proxy_menu(&mut self, ctx: &ProxyContext) {
        self.input.reset_as_command(None);

        if ctx.proxy.is_removable() {
            self.push_instruction(Call::RemoveProxyAccount {
                account: Some(ctx.proxy.account),
            });
        }

        if !self.options.is_empty() {
            self.table_state.select(Some(0));
        }
    }

    fn init_chain_menu(&mut self, ctx: &ChainContext) {
        self.input.reset_as_command(None);

        self.push_instruction(Call::ChainSpecs {
            chain_name: ctx.runtime.to_string(),
        });

        self.push_instruction(Call::Metadata {
            chain_name: ctx.runtime.to_string(),
        });

        if ctx.runtime.is_para_chain() {
            let mut calls = Vec::new();
            if ctx.runtime.is_asset_hub() {
                if CONFIG.features().validators_enabled() {
                    calls.push(Call::AddValidator { stash: None });
                    calls.push(Call::RemoveValidator { stash: None });
                }
                if CONFIG.features().nominators_enabled() {
                    calls.push(Call::AddNominator { stash: None });
                    calls.push(Call::RemoveNominator { stash: None });
                }
            }
            if CONFIG.features().collators_enabled() {
                calls.push(Call::AddCollator { stash: None });
                calls.push(Call::RemoveCollator { stash: None });
            }
            calls.push(Call::AddProxyAccount { account: None });
            calls.push(Call::RemoveProxyAccount { account: None });
            for call in calls {
                self.options
                    .push(Entry::new(Command::Instruction { call, bytes: None }));
            }
        }

        if !self.options.is_empty() {
            self.table_state.select(Some(0));
        }
    }

    pub fn show_validator_commands(&mut self, validator: &Validator, active_era: ActiveEra) {
        let ctx = ValidatorContext {
            era: active_era,
            validator: validator.clone(),
        };
        self.on_init(Context::ValidatorMenu(Box::new(ctx)));
    }

    pub fn show_collator_commands(&mut self, collator: &Collator) {
        let ctx = CollatorContext {
            collator: collator.clone(),
        };
        self.on_init(Context::CollatorMenu(Box::new(ctx)));
    }

    pub fn show_nominator_commands(
        &mut self,
        nominator: &Nominator,
        active_era: ActiveEra,
        drafted: Option<Vec<AccountId32>>,
    ) {
        let ctx = NominatorContext {
            era: active_era,
            nominator: nominator.clone(),
            drafted,
        };
        self.on_init(Context::NominatorMenu(Box::new(ctx)));
    }

    pub fn show_chain_commands(&mut self, chain: &Chain) {
        let ctx = ChainContext {
            runtime: chain.runtime(),
        };
        self.on_init(Context::ChainMenu(Box::new(ctx)));
    }

    pub fn show_proxy_commands(&mut self, proxy: &ProxyState) {
        let ctx = ProxyContext {
            proxy: proxy.clone(),
        };
        self.on_init(Context::ProxyMenu(Box::new(ctx)));
    }

    pub fn show_theme_menu(&mut self, names: Vec<String>, active_name: String) {
        let ctx = ThemeMenuContext { names, active_name };
        self.on_init(Context::ThemeMenu(Box::new(ctx)));
    }

    pub fn show_scan_account(&mut self, call: Call, runtime: SupportedRuntime) {
        self.on_init(Context::ScanAccount(Box::new(ScanAccountContext {
            call,
            runtime,
        })));
    }

    /// The command that adds the account scanned, and the chain it is added from.
    pub fn get_scan_account(&self) -> Option<(Call, SupportedRuntime)> {
        let Context::ScanAccount(ctx) = &self.context else {
            return None;
        };
        Some((ctx.call.clone(), ctx.runtime))
    }

    pub fn show_features(&mut self, states: Vec<FeatureState>) {
        self.on_init(Context::Features(Box::new(FeaturesContext { states })));
    }

    /// Lists the features again, e.g. after one changed, keeping the one selected.
    pub fn update_features(&mut self, states: Vec<FeatureState>) {
        if let Context::Features(ctx) = &mut self.context {
            ctx.states = states;
        }
    }

    /// The feature selected, when the popup is showing the features.
    pub fn get_selected_feature(&self) -> Option<FeatureState> {
        let Context::Features(ctx) = &self.context else {
            return None;
        };
        ctx.states.get(self.table_state.selected()?).copied()
    }

    fn move_feature_selection(&mut self, forward: bool) {
        let Context::Features(ctx) = &self.context else {
            return;
        };
        let len = ctx.states.len();
        if len == 0 {
            return;
        }
        let selected = self.table_state.selected().unwrap_or(0).min(len - 1);
        let next = if forward {
            (selected + 1) % len
        } else {
            (selected + len - 1) % len
        };
        self.table_state.select(Some(next));
    }

    /// Returns the theme names matching the current filter text, when the
    /// popup is showing the theme menu.
    pub fn get_theme_names_filtered(&self) -> Vec<String> {
        let Context::ThemeMenu(ctx) = &self.context else {
            return Vec::new();
        };
        let query = self.input.raw_value().to_lowercase();
        ctx.names
            .iter()
            .filter(|name| to_slug_body(name).contains(&query))
            .cloned()
            .collect()
    }

    /// Returns the name of the currently highlighted theme, when the popup
    /// is showing the theme menu.
    pub fn get_selected_theme(&self) -> Option<String> {
        let names = self.get_theme_names_filtered();
        if names.is_empty() {
            return None;
        }
        let index = self.table_state.selected()?.min(names.len() - 1);
        names.into_iter().nth(index)
    }

    /// Returns the highlighted theme only when the typed filter text fully
    /// matches its slug, e.g. via autocomplete or manual typing.
    pub fn get_confirmed_theme(&self) -> Option<String> {
        let name = self.get_selected_theme()?;
        if self.input.raw_value().to_lowercase() == to_slug_body(&name) {
            Some(name)
        } else {
            None
        }
    }

    pub fn show_confirm_and_sign(&mut self, ctx: &ConfirmationContext) {
        self.on_init(Context::Confirmation(Box::new(ctx.clone())));
    }

    pub fn show_chain_specs_qrcode(&mut self, ctx: &ChainSpecsContext) {
        self.on_init(Context::ChainSpecs(Box::new(ctx.clone())));
    }

    pub fn show_metadata_qrcode(&mut self, ctx: &MetadataContext) {
        self.on_init(Context::Metadata(Box::new(ctx.clone())));
    }

    pub fn show_message(&mut self, msg: impl Into<String>) {
        self.on_init(Context::Message(MessageContext::new(msg)));
    }

    pub fn advance_metadata_frame(&mut self) {
        if let Some(metadata) = self.metadata.as_mut() {
            metadata.advance_frame();
        }
    }

    pub fn is_hidden(&self) -> bool {
        matches!(self.context, Context::None)
    }

    pub fn is_visible(&self) -> bool {
        !self.is_hidden()
    }

    fn move_theme_selection(&mut self, forward: bool) {
        if !matches!(self.context, Context::ThemeMenu(_)) {
            return;
        }
        let len = self.get_theme_names_filtered().len();
        if len == 0 {
            return;
        }
        let selected = self.table_state.selected().unwrap_or(0).min(len - 1);
        let next = if forward {
            if selected == len - 1 {
                0
            } else {
                selected + 1
            }
        } else if selected == 0 {
            len - 1
        } else {
            selected - 1
        };
        self.table_state.select(Some(next));
    }

    pub fn move_down(&mut self) -> Option<Entry<Call>> {
        if matches!(self.context, Context::Features(_)) {
            self.move_feature_selection(true);
            return None;
        }
        if matches!(self.context, Context::ThemeMenu(_)) {
            self.move_theme_selection(true);
            return None;
        }

        let options = self.get_options_filtered();
        if options.is_empty() {
            self.table_state.select(None);
            return None;
        }

        let selected = self
            .table_state
            .selected()
            .unwrap_or(0)
            .min(options.len() - 1);

        let next = if selected == options.len() - 1 {
            0
        } else {
            selected + 1
        };
        self.table_state.select(Some(next));
        options.get(next).cloned()
    }

    pub fn move_up(&mut self) -> Option<Entry<Call>> {
        if matches!(self.context, Context::Features(_)) {
            self.move_feature_selection(false);
            return None;
        }
        if matches!(self.context, Context::ThemeMenu(_)) {
            self.move_theme_selection(false);
            return None;
        }

        let options = self.get_options_filtered();
        if options.is_empty() {
            self.table_state.select(None);
            return None;
        }

        let selected = self
            .table_state
            .selected()
            .unwrap_or(0)
            .min(options.len() - 1);
        let next = if selected == 0 {
            options.len() - 1
        } else {
            selected - 1
        };
        self.table_state.select(Some(next));
        options.get(next).cloned()
    }

    pub fn close(&mut self) {
        self.context = Context::None;
        self.options.clear();
        self.scanner = None;
        self.metadata = None;
        self.table_state.select(None);
        self.input.clear();
        self.input.unfocus();
    }

    pub fn start_scanner(&mut self, ctrl: UnboundedSender<ThreadAction>) {
        self.scanner = Some(ScannerSession::new(ctrl));
    }

    pub fn get_selected(&self) -> Option<Entry<Call>> {
        let options = self.get_options_filtered();
        if options.is_empty() {
            return None;
        }
        self.table_state.selected().and_then(|i| {
            let i = i.min(options.len() - 1);
            options.get(i).cloned()
        })
    }

    pub fn get_options_filtered(&self) -> Vec<Entry<Call>> {
        let input_value = self.input.raw_value();
        let input_command = match input_value.split_once(' ') {
            None => input_value.as_str(),
            Some((command, _)) => command,
        };

        self.options
            .iter()
            .filter(|e| e.command().to_lowercase().starts_with(input_command))
            .cloned()
            .collect()
    }

    pub fn get_selected_call(&self) -> Option<Call> {
        self.get_selected()
            .and_then(|selected| match selected.get_command() {
                Command::Instruction { call, .. } => Some(call),
                _ => None,
            })
    }

    /// The proxy account that signs, while confirming a transaction.
    pub fn get_proxy_account(&self) -> Option<AccountId32> {
        if let Context::Confirmation(ctx) = &self.context {
            Some(ctx.proxy_account)
        } else {
            None
        }
    }

    pub fn get_call_data_bytes(&self) -> Option<Vec<u8>> {
        if let Context::Confirmation(ctx) = &self.context {
            Some(ctx.call_data_bytes.clone())
        } else {
            None
        }
    }

    pub fn get_input_parsed_call(&self) -> Option<Call> {
        self.input.get_parsed_call()
    }

    pub fn get_mode(&self) -> Mode {
        self.context.mode()
    }

    pub fn is_input_empty(&self) -> bool {
        self.input.is_empty()
    }

    pub fn is_validator_menu(&self) -> bool {
        matches!(self.context, Context::ValidatorMenu(_))
    }

    pub fn is_collator_menu(&self) -> bool {
        matches!(self.context, Context::CollatorMenu(_))
    }

    pub fn is_nominator_menu(&self) -> bool {
        matches!(self.context, Context::NominatorMenu(_))
    }

    pub fn is_chain_menu(&self) -> bool {
        matches!(self.context, Context::ChainMenu(_))
    }

    pub fn is_scan_account_mode(&self) -> bool {
        matches!(self.context, Context::ScanAccount(_))
    }

    pub fn is_confirmation_mode(&self) -> bool {
        matches!(self.context, Context::Confirmation(_))
    }

    pub fn is_menu_mode(&self) -> bool {
        matches!(
            self.context,
            Context::ValidatorMenu(_)
                | Context::ChainMenu(_)
                | Context::NominatorMenu(_)
                | Context::ProxyMenu(_)
        )
    }

    pub fn can_close(&self) -> bool {
        matches!(
            self.context,
            Context::ValidatorMenu(_)
                | Context::CollatorMenu(_)
                | Context::ChainMenu(_)
                | Context::NominatorMenu(_)
                | Context::ProxyMenu(_)
                | Context::ThemeMenu(_)
                | Context::Features(_)
                | Context::ScanAccount(_)
                | Context::ChainSpecs(_)
                | Context::Metadata(_)
                | Context::Confirmation(_)
        )
    }

    pub fn is_masked(&self) -> bool {
        self.masked
    }

    pub fn toggle_mask(&mut self) {
        self.masked = !self.is_masked();
    }

    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }

    pub fn update_message(&mut self, msg: impl Into<String>) {
        self.spinner.increment();
        self.context = Context::Message(MessageContext::new(msg));
    }

    pub fn show_upgrade_complete(&mut self, msg: impl Into<String>) {
        self.spinner.complete();
        self.context = Context::Message(MessageContext::new(msg));
    }

    pub fn show_upgrade_error(&mut self) {
        self.spinner.error();
        self.context = Context::Message(MessageContext::new("upgrade failed, check the logs"));
    }

    pub fn update_scanner_frame(&mut self, frame: DynamicImage) {
        let frame_protocol = self.picker.new_resize_protocol(frame);
        if let Some(scanner) = self.scanner.as_mut() {
            scanner.frame_protocol = Some(frame_protocol);
        }
    }

    pub fn set_input_focus(&mut self) -> bool {
        self.input.set_focus()
    }

    pub fn leave_input(&mut self) {
        if matches!(self.get_mode(), Mode::Menu | Mode::ThemeMenu) {
            self.input.clear();
            self.reset_theme_selection_after_filter();
        } else {
            self.input.unfocus();
        }
    }

    pub fn clear_input_focus(&mut self) {
        self.input.unfocus();
    }

    pub fn lock_input(&mut self) {
        self.input.lock_input();
    }

    pub fn set_input_success(&mut self, msg: &str) -> bool {
        self.input.set_success(msg)
    }

    pub fn set_input_error(&mut self, msg: &str) -> bool {
        self.input.set_error(msg)
    }

    pub fn invalidate_input(&mut self, msg: &str) -> bool {
        self.input.invalidate(msg)
    }

    pub fn insert_input_char(&mut self, new_char: char) {
        self.input.insert_char(new_char);
        self.reset_theme_selection_after_filter();
    }

    pub fn delete_input_char(&mut self) {
        self.input.delete_char();

        if self.is_menu_mode() {
            let options = self.get_options_filtered();
            if options.is_empty() {
                self.table_state.select(None);
                return;
            }
            self.table_state.select(Some(0));
        }

        self.reset_theme_selection_after_filter();
    }

    /// Resets the highlighted row to the top match after the theme filter
    /// text changes.
    fn reset_theme_selection_after_filter(&mut self) {
        if !matches!(self.context, Context::ThemeMenu(_)) {
            return;
        }
        let names = self.get_theme_names_filtered();
        if names.is_empty() {
            self.table_state.select(None);
        } else {
            self.table_state.select(Some(0));
        }
    }

    pub fn insert_input_paste_data(&mut self, data: String) {
        self.input.paste_data(data);
    }

    pub fn move_cursor_left(&mut self) {
        self.input.move_cursor_left();
    }

    pub fn move_cursor_right(&mut self) {
        self.input.move_cursor_right();
    }

    pub fn set_input_autocomplete(&mut self) {
        if let Some(call) = self.get_selected_call() {
            self.input.set_value(call.to_string());
            return;
        }

        if let Some(name) = self.get_selected_theme() {
            self.input.set_value(to_slug_body(&name));
            self.reset_theme_selection_after_filter();
        }
    }

    pub fn execute_with_password<F, R, E>(&self, f: F) -> Result<R, E>
    where
        F: FnOnce(&str) -> Result<R, E>,
    {
        self.input.execute_with_password(f)
    }

    pub fn get_input_cursor_position(&self) -> Option<Position> {
        self.input.get_cursor_position()
    }
}

impl Widget for &mut Popup {
    fn render(self, area: Rect, buf: &mut Buffer) {
        match self.get_mode() {
            Mode::Menu => self.render_menu(area, buf),
            Mode::ThemeMenu => self.render_theme_menu(area, buf),
            Mode::Features => self.render_features(area, buf),
            Mode::ScanAccount => self.render_scan_account(area, buf),
            Mode::Confirmation => self.render_confirm_and_sign(area, buf),
            Mode::Message => self.render_message(area, buf),
            Mode::ChainSpecs => self.render_chain_specs_qrcode(area, buf),
            Mode::Metadata => self.render_metadata_qrcode(area, buf),
            Mode::Hidden => {}
        }
    }
}

impl Popup {
    /// The keys available on the commands menu, as `(key, action)`.
    fn keybindings_items(&self) -> Vec<(&'static str, &'static str)> {
        if let Context::ThemeMenu(_) = self.context {
            return self.theme_keybindings();
        }
        if let Context::Features(_) = self.context {
            return self.features_keybindings();
        }
        if let Context::ScanAccount(_) = self.context {
            return vec![("show", "account qr code"), ("esc", "back")];
        }
        if let Context::ChainSpecs(_) = self.context {
            return vec![("scan", "to update chain specs"), ("esc", "back")];
        }
        if let Context::Metadata(_) = self.context {
            return vec![("scan", "to update metadata"), ("esc", "back")];
        }
        if let Context::Confirmation(ctx) = &self.context {
            let authorize = if ctx.runtime.is_qrcode_enabled() {
                ("scan", "to authorize transaction")
            } else {
                ("enter", "sign and submit")
            };
            return vec![authorize, ("esc", "back")];
        }

        if self.input.is_locked() {
            return vec![("esc", "close")];
        }

        let mut items = Vec::new();
        if self.is_input_empty() {
            match self.context {
                Context::ChainMenu(_) => items.push(("← →", "switch chain")),
                Context::ValidatorMenu(_) => items.push(("← →", "switch validator")),
                Context::CollatorMenu(_) => items.push(("← →", "switch collator")),
                _ => {}
            }
        }

        if !self.input.is_focused() {
            items.push(("tab", "edit"));
            items.push(("↑ ↓", "select"));
            items.push(("esc", "close"));
            return items;
        }

        // A command that can run has nothing left to autocomplete nor to select
        if self.get_input_parsed_call().is_some() {
            items.push(("enter", "confirm"));
        } else {
            items.push(("tab", "autocomplete"));
            items.push(("↑ ↓", "select"));
        }
        items.push(("esc", "clear"));
        items
    }

    /// The keys available on the features popup.
    fn features_keybindings(&self) -> Vec<(&'static str, &'static str)> {
        let mut items = Vec::new();
        if let Some(state) = self.get_selected_feature() {
            items.push(("space", state.toggle_label()));
        }
        if CONFIG.pending_restart() {
            items.push(("enter", "restart"));
        }
        items.push(("↑ ↓", "select"));
        items.push(("esc", "close"));
        items
    }

    /// The keys available on the themes menu.
    fn theme_keybindings(&self) -> Vec<(&'static str, &'static str)> {
        if !self.input.is_focused() {
            return vec![("tab", "edit"), ("↑ ↓", "select"), ("esc", "close")];
        }
        let mut items = Vec::new();
        if self.get_confirmed_theme().is_some() {
            items.push(("enter", "confirm"));
        } else {
            items.push(("tab", "autocomplete"));
            items.push(("↑ ↓", "select"));
        }
        items.push(("esc", "clear"));
        items
    }

    /// The keybindings of the popup header, the key in the base style and its action as a label.
    fn keybindings(&self) -> Vec<Span<'static>> {
        let theme = self.theme;
        let mut spans = Vec::new();
        for (i, (key, action)) in self.keybindings_items().into_iter().enumerate() {
            if i > 0 {
                spans.push(Span::raw("   "));
            }
            spans.push(Span::styled(key, theme.paragraph.base));
            spans.push(Span::raw(" "));
            spans.push(Span::styled(action, theme.paragraph.label));
        }
        spans
    }

    fn render_header(
        &self,
        title: Option<String>,
        label: Option<String>,
        area: Rect,
        buf: &mut Buffer,
    ) {
        let theme = self.theme;
        let block = Block::new()
            .style(theme.block.popup_header)
            .padding(Padding::new(2, 2, 1, 1));

        let mut header_line = vec![];

        if let Some(title) = title {
            header_line.push(Span::styled(
                format!("{} ", title),
                theme.paragraph.header(true),
            ));
        }

        if let Some(label) = label {
            header_line.push(Span::styled(label, theme.paragraph.label(true)));
        }

        let keybindings = self.keybindings();
        let inner = block.inner(area);
        let title_width: usize = header_line.iter().map(|s| s.width()).sum();
        let keybindings_width: usize = keybindings.iter().map(|s| s.width()).sum();
        let keybindings_visible = title_width + 3 + keybindings_width <= inner.width as usize;

        let header = Line::from(header_line).alignment(Alignment::Left);
        let top = Paragraph::new(header)
            .block(block)
            .wrap(Wrap { trim: false });

        Clear.render(area, buf);
        top.render(area, buf);

        if keybindings_visible {
            Paragraph::new(Line::from(keybindings).alignment(Alignment::Right)).render(inner, buf);
        }
    }

    fn render_menu(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.theme;
        let options = self.get_options_filtered();
        let rows = options
            .iter()
            .map(|entry| to_row(entry.get_command(), self.get_mode()));

        let (title, label) = match &self.context {
            Context::ValidatorMenu(ctx) => {
                let label = (!ctx.validator.commands.is_empty())
                    .then(|| format!("({})", ctx.validator.host(self.masked)));
                (Some(ctx.validator.display_identity()), label)
            }
            Context::CollatorMenu(ctx) => {
                let label = (!ctx.collator.commands.is_empty())
                    .then(|| format!("({})", ctx.collator.host(self.masked)));
                (Some(ctx.collator.display_identity()), label)
            }
            Context::ChainMenu(ctx) => (Some(ctx.runtime.as_str_long().to_uppercase()), None),
            Context::NominatorMenu(ctx) => (Some(ctx.nominator.to_compact_string(6)), None),
            Context::ProxyMenu(ctx) => (Some(ctx.proxy.compact_address(6)), None),
            _ => (None, None),
        };

        let details_len = (options.len() as u16 + 5).clamp(4, 10);
        let [top_area, details_area, input_area] = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Max(details_len),
                Constraint::Length(5),
            ])
            .flex(Flex::End)
            .areas(area);

        self.render_header(title, label, top_area, buf);

        let widths = [
            Constraint::Length(1),
            Constraint::Length(22),
            Constraint::Fill(2),
            Constraint::Length(2),
        ];

        let block = Block::new()
            .style(theme.block.popup_header)
            .padding(Padding::bottom(1));

        let table = Table::new(rows, widths)
            .block(block)
            .header(Row::new(["", "command", "description", ""]).style(theme.table.header))
            .style(theme.table.base)
            .row_highlight_style(theme.table.row_highlight(true));

        Clear.render(details_area, buf);
        StatefulWidget::render(table, details_area, buf, &mut self.table_state);

        let call = self.get_selected_call();
        self.input
            .as_command(call, self.theme)
            .render(input_area, buf);
    }

    fn render_theme_menu(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.theme;

        let Context::ThemeMenu(_) = &self.context else {
            return;
        };

        let names = self.get_theme_names_filtered();
        let selected_display_name = self.get_selected_theme().map(|name| to_slug_body(&name));

        let rows = names
            .iter()
            .map(|name| Row::new([Cell::from(""), Cell::from(to_slug(name)), Cell::from("")]));

        let details_len = (names.len() as u16 + 5).clamp(4, 10);
        let [top_area, details_area, hint_area] = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Max(details_len),
                Constraint::Length(5),
            ])
            .flex(Flex::End)
            .areas(area);

        self.render_header(Some("THEMES".to_string()), None, top_area, buf);

        // The column spacing adds one to the gutter, so the themes line up with the title
        let widths = [
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(2),
        ];

        let block = Block::new()
            .style(theme.block.popup_header)
            .padding(Padding::bottom(1));

        let table = Table::new(rows, widths)
            .block(block)
            .header(Row::new(["", "command", ""]).style(theme.table.header))
            .style(theme.table.base)
            .row_highlight_style(theme.table.row_highlight(true));

        Clear.render(details_area, buf);
        StatefulWidget::render(table, details_area, buf, &mut self.table_state);

        let has_match = self.get_confirmed_theme().is_some();
        let [input_area] = Layout::vertical([Constraint::Length(3)]).areas(hint_area);
        self.input
            .as_filter(theme, selected_display_name, has_match)
            .render(input_area, buf);
    }

    fn render_features(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.theme;

        let Context::Features(ctx) = &self.context else {
            return;
        };

        let rows = ctx.states.iter().map(|state| {
            let msg = if state.pending_restart() {
                "restart required"
            } else if state.changed {
                "overridden"
            } else {
                ""
            };
            Row::new([
                Cell::from(""),
                Cell::from(state.symbol()),
                Cell::from(state.feature.key()),
                Cell::from(state.feature.scopes_label()),
                Cell::from(state.feature.description()),
                Cell::from(
                    Line::from(Span::styled(msg, theme.paragraph.base_italic))
                        .alignment(Alignment::Right),
                ),
                Cell::from(""),
            ])
        });

        let details_len = (ctx.states.len() as u16 + 3).clamp(4, 20);
        let [top_area, details_area] = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Max(details_len)])
            .flex(Flex::End)
            .areas(area);

        self.render_header(Some("OPTIONS".to_string()), None, top_area, buf);

        let widths = [
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(24),
            Constraint::Length(12),
            Constraint::Fill(1),
            Constraint::Length(16),
            Constraint::Length(2),
        ];

        let block = Block::new()
            .style(theme.block.popup_header)
            .padding(Padding::bottom(1));

        let table = Table::new(rows, widths)
            .block(block)
            .header(
                Row::new(["", "", "feature", "scope", "description", ""]).style(theme.table.header),
            )
            .style(theme.table.base)
            .row_highlight_style(theme.table.row_highlight(true));

        Clear.render(details_area, buf);
        StatefulWidget::render(table, details_area, buf, &mut self.table_state);
    }

    fn render_scan_account(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.theme;

        let Context::ScanAccount(ctx) = &self.context else {
            return;
        };

        let title = ctx.runtime.as_str_long().to_uppercase();
        let label = format!("/{}", ctx.call.to_method());

        let [top_area, scanner_area] = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Length(22)])
            .flex(Flex::End)
            .areas(area);

        self.render_header(Some(title), Some(label), top_area, buf);

        Clear.render(scanner_area, buf);
        Block::new()
            .style(theme.qrcode.scanner)
            .padding(Padding::proportional(1))
            .render(scanner_area, buf);
        if let Some(scanner) = self.scanner.as_mut() {
            if let Some(frame) = scanner.frame_protocol.as_mut() {
                ScannerWidget::new(frame)
                    .set_title("Show the account's QR code")
                    .set_title_style(theme.qrcode.title)
                    .set_helper("Position the QR code inside the frame")
                    .set_helper_style(theme.qrcode.label)
                    .set_style(theme.qrcode.scanner)
                    .render(scanner_area, buf);
            }
        }
    }

    fn render_confirm_and_sign(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.theme;

        let Context::Confirmation(ctx) = &self.context else {
            return;
        };

        let runtime_version_value = format!("{}/{}", ctx.runtime.legacy_name(), ctx.spec_version);
        let stash = ctx.stash_identity.clone();
        let proxy = ctx.proxy_identity.clone();
        let method = truncate_method(&ctx.call, ctx.runtime.account_format(), 64);
        let call_data = truncate_hex(&ctx.call_data_bytes, 24);
        let qr_bytes = if ctx.runtime.is_qrcode_enabled() {
            Some(ctx.qr_bytes.clone())
        } else {
            None
        };

        // The way to authorize the transaction is the first of the keybindings
        let header = Line::from(self.keybindings()).alignment(Alignment::Right);
        let runtime_version = Line::from(vec![
            Span::styled("runtime version ", theme.paragraph.label_inverse),
            Span::raw(runtime_version_value),
        ]);
        let stash = Line::from(vec![
            Span::styled("stash ", theme.paragraph.label_inverse),
            Span::raw(stash),
        ]);
        let method = Line::from(vec![
            Span::styled("method ", theme.paragraph.label_inverse),
            Span::raw(method),
        ]);
        let proxy = Line::from(vec![
            Span::styled("proxy account ", theme.paragraph.label_inverse),
            Span::raw(proxy),
        ]);

        let available_width = usize::from(area.width.saturating_sub(4));
        let left_text = format!("call data {call_data}");
        let right_text = "ctrl+shift+c copy";
        let spaces = available_width
            .saturating_sub(left_text.width())
            .saturating_sub(right_text.width());

        let call_data = Line::from(vec![
            Span::styled("call data ", theme.paragraph.label_inverse),
            Span::raw(call_data),
            Span::raw(" ".repeat(spaces)),
            Span::styled("ctrl+shift+c", theme.paragraph.base),
            Span::raw(" "),
            Span::styled("copy", theme.paragraph.label_inverse),
        ]);

        let details = Paragraph::new(vec![
            header,
            runtime_version,
            stash,
            method,
            proxy,
            call_data,
        ])
        .block(
            Block::new()
                .style(theme.block.popup_header)
                .padding(Padding::proportional(1)),
        )
        .wrap(Wrap { trim: false });

        match qr_bytes {
            Some(qr_bytes) => self.render_transaction_qrcode(&qr_bytes, details, area, buf),
            None => self.render_password_input(details, area, buf),
        }
    }

    fn render_transaction_qrcode(
        &mut self,
        qr_bytes: &[u8],
        details: Paragraph<'_>,
        area: Rect,
        buf: &mut Buffer,
    ) {
        let theme = self.theme;

        let qrcode = QrCodeWidget::new(qr_bytes);

        let [details_area, sign_area] = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Max(7), Constraint::Length(qrcode.height())])
            .flex(Flex::End)
            .areas(area);

        Clear.render(details_area, buf);
        Clear.render(sign_area, buf);
        details.render(details_area, buf);

        let [qrcode_area, scanner_area] = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(70), Constraint::Fill(1)])
            .areas(sign_area);

        qrcode
            .block(Block::default().style(theme.qrcode.base))
            .style(theme.qrcode.base)
            .render(qrcode_area, buf);

        if let Some(scanner) = self.scanner.as_mut() {
            if let Some(frame) = scanner.frame_protocol.as_mut() {
                ScannerWidget::new(frame)
                    .set_title("Show the signed transaction QR code")
                    .set_title_style(theme.qrcode.title)
                    .set_helper("Position the QR code inside the frame")
                    .set_helper_style(theme.qrcode.label)
                    .set_style(theme.qrcode.scanner)
                    .render(scanner_area, buf);
            }
        }
    }

    fn render_password_input(&self, details: Paragraph<'_>, area: Rect, buf: &mut Buffer) {
        let [details_area, sign_area] = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Max(7), Constraint::Length(5)])
            .flex(Flex::End)
            .areas(area);

        details.render(details_area, buf);
        self.input.as_password(self.theme).render(sign_area, buf);
    }

    fn render_message(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.theme;

        let Context::Message(ctx) = &self.context else {
            return;
        };

        let [area] = Layout::horizontal([Constraint::Max(56)]).areas(area);

        Clear.render(area, buf);

        let row = Row::new([
            Cell::from(Line::from(ctx.msg.clone())),
            Cell::from(Line::from(self.spinner.status()).alignment(Alignment::Right)),
        ]);

        let table = Table::new([row], [Constraint::Fill(1), Constraint::Length(7)])
            .style(theme.table.base)
            .block(
                Block::new()
                    .style(theme.block.main)
                    .padding(Padding::proportional(1)),
            );

        StatefulWidget::render(table, area, buf, &mut self.table_state);
    }

    fn render_chain_specs_qrcode(&self, area: Rect, buf: &mut Buffer) {
        let theme = self.theme;

        let Context::ChainSpecs(ctx) = &self.context else {
            return;
        };

        let runtime_version_value = format!("{}/{}", ctx.runtime.legacy_name(), ctx.spec_version);
        let genesis_hash_value = format!("0x{}", hex::encode(ctx.runtime.chain_genesis_hash().0));
        let account_format_value = ctx.runtime.account_format().to_string();
        let unit_value = ctx.runtime.token_symbol().to_string();
        let qr_bytes = ctx.qr_bytes.clone();

        let header = Line::from(self.keybindings()).alignment(Alignment::Right);
        let runtime_version = Line::from(vec![
            Span::styled("runtime version ", theme.paragraph.label_inverse),
            Span::raw(runtime_version_value),
        ]);
        let genesis_hash = Line::from(vec![
            Span::styled("genesis hash ", theme.paragraph.label_inverse),
            Span::raw(genesis_hash_value),
        ]);
        let account_format = Line::from(vec![
            Span::styled("address prefix ", theme.paragraph.label_inverse),
            Span::raw(account_format_value),
        ]);
        let unit = Line::from(vec![
            Span::styled("unit ", theme.paragraph.label_inverse),
            Span::raw(unit_value),
        ]);

        let details = Paragraph::new(vec![
            header,
            runtime_version,
            genesis_hash,
            account_format,
            unit,
        ])
        .block(
            Block::new()
                .style(theme.block.popup_header)
                .padding(Padding::proportional(1)),
        )
        .wrap(Wrap { trim: false });

        let qrcode = QrCodeWidget::new(&qr_bytes);
        let [details_area, qrcode_area] = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Max(7), Constraint::Length(qrcode.height())])
            .flex(Flex::End)
            .areas(area);

        Clear.render(details_area, buf);
        Clear.render(qrcode_area, buf);
        details.render(details_area, buf);

        qrcode
            .block(Block::default().style(theme.qrcode.base))
            .style(theme.qrcode.base)
            .render(qrcode_area, buf);
    }

    fn render_metadata_qrcode(&mut self, area: Rect, buf: &mut Buffer) {
        let theme = self.theme;

        let Context::Metadata(ctx) = &self.context else {
            return;
        };

        let runtime_version_value = format!("{}/{}", ctx.runtime.legacy_name(), ctx.spec_version);
        let genesis_hash_value = format!("0x{}", hex::encode(ctx.runtime.chain_genesis_hash().0));

        let Some(metadata_state) = self.metadata.as_ref() else {
            return;
        };
        let Some(qrcode) = metadata_state.frame() else {
            return;
        };

        let header = Line::from(self.keybindings()).alignment(Alignment::Right);
        let runtime_version = Line::from(vec![
            Span::styled("runtime version ", theme.paragraph.label_inverse),
            Span::raw(runtime_version_value),
        ]);
        let genesis_hash = Line::from(vec![
            Span::styled("genesis hash ", theme.paragraph.label_inverse),
            Span::raw(genesis_hash_value),
        ]);

        let details = Paragraph::new(vec![header, runtime_version, genesis_hash])
            .block(
                Block::new()
                    .style(theme.block.popup_header)
                    .padding(Padding::proportional(1)),
            )
            .wrap(Wrap { trim: false });

        let qrcode = MetadataWidget::new(qrcode);
        let [details_area, qrcode_area] = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Max(7), Constraint::Length(qrcode.height())])
            .flex(Flex::End)
            .areas(area);

        Clear.render(details_area, buf);
        Clear.render(qrcode_area, buf);
        details.render(details_area, buf);

        qrcode
            .block(Block::default().style(theme.qrcode.base))
            .style(theme.qrcode.base)
            .render(qrcode_area, buf);
    }
}

pub fn to_row(command: Command<Call>, mode: Mode) -> Row<'static> {
    match command {
        Command::Instruction { call, .. } => {
            let mut cols = Vec::new();

            if mode == Mode::Menu {
                cols.push("".to_string());
                cols.push(format!("/{call}"));
                cols.push(call.description());
                cols.push("".to_string());
            }

            Row::new(cols)
        }
        Command::Text(text) => Row::new(vec![text.to_string()]),
        _ => Row::new(vec!["".to_string()]),
    }
}

/// Formats a theme name as a slug, e.g. "Suno Dark" -> "suno_dark".
fn to_slug_body(name: &str) -> String {
    name.to_lowercase().replace(' ', "_")
}

/// Formats a theme name as a `/command`-style slug, e.g. "Suno Dark" -> "/suno_dark".
fn to_slug(name: &str) -> String {
    format!("/{}", to_slug_body(name))
}

/// The method with the start of each target, in the format of the chain.
fn nominate_method(targets: &[AccountId32], account_format: u16) -> String {
    let mut method = "staking.nominate".to_string();
    for target in targets.iter() {
        let address = to_address_string(target, account_format);
        method.push_str(&format!(" {}..", &address[..4]));
    }
    method
}

fn truncate_method(call: &Call, account_format: u16, max_length: usize) -> String {
    if let Call::Nominate { targets } = call {
        return nominate_method(targets, account_format);
    }
    let method = call.to_method();
    if method.len() > max_length {
        format!("{}..", method.chars().take(max_length).collect::<String>())
    } else {
        method
    }
}

fn truncate_hex(bytes: &[u8], max_length: usize) -> String {
    let encoded = hex::encode(bytes);
    if encoded.len() > max_length {
        format!(
            "0x{}..",
            encoded.chars().take(max_length).collect::<String>()
        )
    } else {
        format!("0x{encoded}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use suno_primitives::{
        proxy::{ProxyKey, SupportedProxy},
        staking::StakeLedger,
    };

    /// A chain menu with the add validator command, set up without reading the config.
    fn chain_menu() -> Popup {
        let mut popup = Popup::default();
        popup.input.reset_as_command(None);
        popup
            .input
            .set_valid_commands(vec![Call::AddValidator { stash: None }.to_string()]);
        popup.context = Context::ChainMenu(Box::new(ChainContext {
            runtime: SupportedRuntime::AssetHubKusama,
        }));
        popup.set_input_focus();
        popup
    }

    fn keys(popup: &Popup) -> Vec<&'static str> {
        popup
            .keybindings_items()
            .into_iter()
            .map(|(k, _)| k)
            .collect()
    }

    #[test]
    fn test_the_changes_of_a_nominator_can_be_discarded_from_its_commands() {
        let runtime = SupportedRuntime::AssetHubKusama;
        let nominator = Nominator::new(runtime, AccountId32::from([1; 32]));
        let mut popup = Popup::default();
        popup.show_nominator_commands(
            &nominator,
            ActiveEra::default(),
            Some(vec![AccountId32::from([2; 32])]),
        );
        for c in "reset_targets".chars() {
            popup.insert_input_char(c);
        }
        assert_eq!(popup.get_input_parsed_call(), Some(Call::ResetTargets));
    }

    #[test]
    fn test_nominate_method_lists_the_start_of_the_targets() {
        let targets = vec![AccountId32::from([1; 32]); 7];
        let start = format!(" {}..", &to_address_string(&targets[0], 0)[..4]);
        assert_eq!(
            truncate_method(&Call::Nominate { targets }, 0, 64),
            format!("staking.nominate{}", start.repeat(7))
        );
    }

    #[test]
    fn test_nominate_needs_targets_drafted_and_a_proxy_able_to() {
        let runtime = SupportedRuntime::AssetHubPolkadot;
        let is_listed = |proxy_type, drafted: Option<usize>| {
            let drafted = drafted.map(|n| vec![AccountId32::from([2; 32]); n]);
            let mut nominator = Nominator::new(runtime, AccountId32::from([1; 32]));
            nominator.set_ledger(StakeLedger::new(10, 10, vec![]));
            nominator.proxies.insert(ProxyKey::new(runtime, proxy_type));
            let mut popup = Popup::default();
            popup.show_nominator_commands(&nominator, ActiveEra::default(), drafted);
            for c in "nominate".chars() {
                popup.insert_input_char(c);
            }
            popup.get_input_parsed_call() == Some(Call::Nominate { targets: vec![] })
        };

        assert!(is_listed(SupportedProxy::Staking, Some(1)));
        assert!(is_listed(SupportedProxy::NonTransfer, Some(1)));
        assert!(!is_listed(SupportedProxy::StakingOperator, Some(1)));
        // No changes to submit, or every target removed
        assert!(!is_listed(SupportedProxy::Staking, None));
        assert!(!is_listed(SupportedProxy::Staking, Some(0)));
    }

    #[test]
    fn test_legend_changes_chain_only_while_nothing_is_typed() {
        let mut popup = chain_menu();
        assert_eq!(keys(&popup), vec!["← →", "tab", "↑ ↓", "esc"]);

        popup.insert_input_char('a');
        assert_eq!(keys(&popup), vec!["tab", "↑ ↓", "esc"]);
    }

    #[test]
    fn test_legend_closes_the_popup_once_the_input_is_unfocused() {
        let mut popup = chain_menu();
        assert_eq!(popup.keybindings_items().last(), Some(&("esc", "clear")));

        popup.clear_input_focus();
        assert_eq!(
            popup.keybindings_items(),
            vec![
                ("← →", "switch chain"),
                ("tab", "edit"),
                ("↑ ↓", "select"),
                ("esc", "close")
            ]
        );
    }

    #[test]
    fn test_leaving_the_input_clears_what_was_typed() {
        let mut popup = chain_menu();
        for c in "add_val".chars() {
            popup.insert_input_char(c);
        }
        assert!(!popup.is_input_empty());

        popup.leave_input();
        assert!(popup.is_input_empty());
        assert!(!popup.input.is_focused());
    }

    #[test]
    fn test_legend_confirms_only_a_valid_command() {
        let mut popup = chain_menu();
        for c in "add_validator".chars() {
            popup.insert_input_char(c);
        }
        assert_eq!(keys(&popup), vec!["enter", "esc"]);
    }
}
