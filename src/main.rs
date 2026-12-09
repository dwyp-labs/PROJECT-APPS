use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
struct Transaction {
    id: u64,
    name: String,
    category: String,
    date: String,
    amount_cents: i64,
    income: bool,
    initials: String,
    color: String,
}

fn main() {
    dioxus::launch(app);
}

fn app() -> Element {
    let mut transactions = use_signal(Vec::<Transaction>::new);
    let mut next_transaction_id = use_signal(|| 1_u64);
    let mut active_tab = use_signal(|| "Overview".to_string());
    let mut dark_mode = use_signal(|| false);
    let mut filter = use_signal(|| "All".to_string());
    let mut sort_by = use_signal(|| "Newest".to_string());
    let mut search = use_signal(String::new);
    let mut show_modal = use_signal(|| false);
    let mut editing_id = use_signal(|| None::<u64>);
    let mut confirm_clear = use_signal(|| false);
    let mut form_name = use_signal(String::new);
    let mut form_category = use_signal(|| "Lifestyle".to_string());
    let mut form_amount = use_signal(String::new);
    let mut form_kind = use_signal(|| false);
    let mut form_error = use_signal(String::new);
    let mut budget_limit = use_signal(|| 0_i64);
    let mut budget_input = use_signal(String::new);
    let mut budget_error = use_signal(String::new);
    let mut profile_name = use_signal(|| "Jordan Davis".to_string());
    let mut profile_input = use_signal(|| "Jordan Davis".to_string());

    let all_transactions = transactions();
    let transaction_count = all_transactions.len();
    let income_count = all_transactions
        .iter()
        .filter(|transaction| transaction.income)
        .count();
    let expense_count = transaction_count - income_count;
    let income_total: i64 = all_transactions
        .iter()
        .filter(|transaction| transaction.income)
        .map(|transaction| transaction.amount_cents)
        .sum();
    let expense_total: i64 = all_transactions
        .iter()
        .filter(|transaction| !transaction.income)
        .map(|transaction| transaction.amount_cents)
        .sum();
    let balance = income_total - expense_total;
    let category_totals = [
        all_transactions
            .iter()
            .filter(|t| !t.income && t.category == "Housing")
            .map(|t| t.amount_cents)
            .sum::<i64>(),
        all_transactions
            .iter()
            .filter(|t| !t.income && t.category == "Food & dining")
            .map(|t| t.amount_cents)
            .sum::<i64>(),
        all_transactions
            .iter()
            .filter(|t| !t.income && t.category == "Lifestyle")
            .map(|t| t.amount_cents)
            .sum::<i64>(),
        all_transactions
            .iter()
            .filter(|t| {
                !t.income
                    && !["Housing", "Food & dining", "Lifestyle"].contains(&t.category.as_str())
            })
            .map(|t| t.amount_cents)
            .sum::<i64>(),
    ];
    let category_percentages = category_totals.map(|amount| {
        if expense_total == 0 {
            0.0
        } else {
            amount as f64 * 100.0 / expense_total as f64
        }
    });
    let donut_style = if expense_total == 0 {
        "background: conic-gradient(#edf1ef 0 100%)".to_string()
    } else {
        format!(
            "background: conic-gradient(#67bd96 0 {0:.1}%, #d2c4f0 {0:.1}% {1:.1}%, #efbd98 {1:.1}% {2:.1}%, #a8c6df {2:.1}% 100%)",
            category_percentages[0],
            category_percentages[0] + category_percentages[1],
            category_percentages[0] + category_percentages[1] + category_percentages[2],
        )
    };
    let savings_rate = if income_total == 0 {
        0.0
    } else {
        (income_total - expense_total) as f64 * 100.0 / income_total as f64
    };
    let savings_progress = savings_rate.max(0.0).min(100.0);
    let current_budget = budget_limit();
    let budget_percent = if current_budget > 0 {
        (expense_total as f64 * 100.0 / current_budget as f64).min(100.0)
    } else {
        0.0
    };
    let budget_remaining = (current_budget - expense_total).max(0);
    let query = search().to_lowercase();
    let mut visible_transactions: Vec<Transaction> = all_transactions
        .iter()
        .cloned()
        .filter(|transaction| match filter().as_str() {
            "Income" => transaction.income,
            "Expenses" => !transaction.income,
            _ => true,
        })
        .filter(|transaction| {
            query.is_empty()
                || transaction.name.to_lowercase().contains(&query)
                || transaction.category.to_lowercase().contains(&query)
        })
        .collect();
    match sort_by().as_str() {
        "Oldest" => visible_transactions.sort_by_key(|transaction| transaction.id),
        "Amount high" => {
            visible_transactions.sort_by(|left, right| right.amount_cents.cmp(&left.amount_cents))
        }
        "Amount low" => {
            visible_transactions.sort_by(|left, right| left.amount_cents.cmp(&right.amount_cents))
        }
        _ => visible_transactions.sort_by(|left, right| right.id.cmp(&left.id)),
    }
    let income_path = transaction_amount_path(&all_transactions, true);
    let expense_path = transaction_amount_path(&all_transactions, false);
    let income_area_path = if income_path.is_empty() {
        String::new()
    } else {
        format!("{income_path} L490 140 L0 140 Z")
    };
    let expense_area_path = if expense_path.is_empty() {
        String::new()
    } else {
        format!("{expense_path} L490 140 L0 140 Z")
    };

    rsx! {
        document::Stylesheet { href: asset!("/assets/main.css") }
        div { class: if dark_mode() { "app-shell dark-theme" } else { "app-shell" },
            aside { class: "sidebar",
                div { class: "brand",
                    div { class: "brand-mark", "p" }
                    span { "pocket" }
                    span { class: "brand-light", "ledger" }
                }
                div { class: "workspace-label", "WORKSPACE" }
                nav { class: "primary-nav",
                    button {
                        class: if active_tab() == "Overview" { "nav-item active" } else { "nav-item" },
                        onclick: move |_| active_tab.set("Overview".to_string()),
                        span { class: "nav-icon", "◫" } "Overview"
                    }
                    button {
                        class: if active_tab() == "Transactions" { "nav-item active" } else { "nav-item" },
                        onclick: move |_| active_tab.set("Transactions".to_string()),
                        span { class: "nav-icon", "↔" } "Transactions"
                        span { class: "nav-count", "{transaction_count}" }
                    }
                    button {
                        class: if active_tab() == "Budgets" { "nav-item active" } else { "nav-item" },
                        onclick: move |_| active_tab.set("Budgets".to_string()),
                        span { class: "nav-icon", "◷" } "Budgets"
                    }
                    button {
                        class: if active_tab() == "Insights" { "nav-item active" } else { "nav-item" },
                        onclick: move |_| active_tab.set("Insights".to_string()),
                        span { class: "nav-icon", "⌁" } "Insights"
                    }
                }

                div { class: "sidebar-spacer" }
                div { class: "sidebar-card",
                    div { class: "sidebar-card-icon", "✦" }
                    strong { "Your money, in focus." }
                    p { "Small steps today make a brighter tomorrow." }
                    div { class: "sidebar-card-art",
                        span { class: "art-coin coin-one", "$" }
                        span { class: "art-coin coin-two", "$" }
                        span { class: "art-plant" }
                    }
                }
                nav { class: "secondary-nav",
                    button { class: "nav-item", onclick: move |_| active_tab.set("Settings".to_string()),
                        span { class: "nav-icon", "⚙" } "Settings"
                    }
                    button { class: "nav-item", onclick: move |_| active_tab.set("Help center".to_string()),
                        span { class: "nav-icon", "?" } "Help center"
                    }
                }
                button { class: "profile",
                    div { class: "avatar", "JD" }
                    div { class: "profile-copy",
                        strong { "{profile_name}" }
                        span { "Free plan" }
                    }
                    button {
                        class: "profile-more",
                        aria_label: "Open settings",
                        onclick: move |_| active_tab.set("Settings".to_string()),
                        "···"
                    }
                }
            }

            main { class: "main-content",
                header { class: "topbar",
                    div { class: "breadcrumb",
                        span { "Workspace" }
                        span { class: "crumb-separator", "/" }
                        strong { "{active_tab}" }
                    }
                    div { class: "topbar-actions",
                        label { class: "search-box",
                            span { class: "search-icon", "⌕" }
                            input {
                                r#type: "search",
                                placeholder: "Search anything...",
                                value: "{search}",
                                oninput: move |event| search.set(event.value())
                            }
                            kbd { "⌘ K" }
                        }
                        button {
                            class: "icon-button theme-toggle",
                            aria_label: if dark_mode() { "Switch to light mode" } else { "Switch to dark mode" },
                            title: if dark_mode() { "Switch to light mode" } else { "Switch to dark mode" },
                            onclick: move |_| dark_mode.set(!dark_mode()),
                            if dark_mode() { "☀" } else { "☾" }
                        }
                        button {
                            class: "icon-button notification-button",
                            aria_label: "Open transactions",
                            onclick: move |_| active_tab.set("Transactions".to_string()),
                            "♧"
                            span { class: "notification-dot" }
                        }
                        div { class: "topbar-divider" }
                        button {
                            class: "avatar topbar-avatar",
                            aria_label: "Open settings",
                            onclick: move |_| active_tab.set("Settings".to_string()),
                            "JD"
                        }
                    }
                }

                div { class: "page-content",
                    section { class: "page-heading",
                        div {
                            p { class: "eyebrow", "PERSONAL FINANCE" }
                            h1 {
                                if active_tab() == "Overview" {
                                    "Welcome back, {profile_name} "
                                } else {
                                    "{active_tab}"
                                }
                                span { class: "wave", "✦" }
                            }
                            p { class: "page-subtitle",
                                if active_tab() == "Overview" {
                                    "Here's what's happening with your money today."
                                } else {
                                    "Manage and review your finances."
                                }
                            }
                        }
                        button { class: "button button-primary", onclick: move |_| {
                            editing_id.set(None);
                            form_name.set(String::new());
                            form_amount.set(String::new());
                            form_category.set("Lifestyle".to_string());
                            form_kind.set(false);
                            form_error.set(String::new());
                            show_modal.set(true);
                        },
                            span { class: "button-plus", "+" } "Add transaction"
                        }
                    }

                    if active_tab() == "Overview" {
                    section { class: "summary-grid",
                        article { class: "summary-card balance-card",
                            div { class: "summary-top",
                                span { class: "summary-label", "Total balance" }
                                span { class: "summary-icon balance-icon", "◈" }
                            }
                            div { class: "summary-value", "{money(balance)}" }
                            div { class: "summary-foot", "Based on recorded transactions" }
                            div { class: "summary-mini-note", "{transaction_count} transactions" }
                        }
                        article { class: "summary-card",
                            div { class: "summary-top",
                                span { class: "summary-label", "Income" }
                                span { class: "summary-icon income-icon", "↓" }
                            }
                            div { class: "summary-value", "{money(income_total)}" }
                            div { class: "summary-foot", "Income recorded" }
                            div { class: "summary-mini-note", "{income_count} entries" }
                        }
                        article { class: "summary-card",
                            div { class: "summary-top",
                                span { class: "summary-label", "Expenses" }
                                span { class: "summary-icon expense-icon", "↑" }
                            }
                            div { class: "summary-value", "{money(expense_total)}" }
                            div { class: "summary-foot", "Expenses recorded" }
                            div { class: "summary-mini-note", "{expense_count} entries" }
                        }
                        article { class: "summary-card savings-card",
                            div { class: "summary-top",
                                span { class: "summary-label", "Savings rate" }
                                span { class: "summary-icon savings-icon", "✳" }
                            }
                            div { class: "summary-value", "{savings_rate:.1}%" }
                            div { class: "summary-foot", "Savings from recorded income" }
                            div { class: "savings-progress",
                                div { class: "progress-track",
                                    div { class: "progress-fill", style: "width: {savings_progress:.1}%" }
                                }
                                span { "Monthly goal: 70%" }
                            }
                        }
                    }

                    section { class: "analytics-grid",
                        article { class: "panel cashflow-panel",
                            div { class: "panel-heading",
                                div {
                                    h2 { "Cash flow" }
                                    p { "Transaction amounts in entry order" }
                                }
                                span { class: "chart-period", "All recorded transactions" }
                            }
                            div { class: "chart-legend",
                                span { class: "legend-item", i { class: "legend-dot income-dot" } "Income" }
                                span { class: "legend-item", i { class: "legend-dot expense-dot" } "Expenses" }
                                span { class: "chart-total",
                                    "Net cash flow "
                                    strong { "{money(income_total - expense_total)}" }
                                }
                            }
                            div { class: "chart-wrap",
                                if transaction_count == 0 {
                                    div { class: "chart-empty", "Add transactions to see your cash flow." }
                                } else {
                                div { class: "chart-y-labels",
                                    span { "High" } span { "Amount" } span { "Low" }
                                }
                                svg { class: "cashflow-chart", view_box: "0 0 490 140", preserve_aspect_ratio: "none",
                                    defs {
                                        linearGradient { id: "income-fill", x1: "0", x2: "0", y1: "0", y2: "1",
                                            stop { offset: "0%", stop_color: "#a7e8d2", stop_opacity: "0.46" }
                                            stop { offset: "100%", stop_color: "#a7e8d2", stop_opacity: "0.01" }
                                        }
                                        linearGradient { id: "expense-fill", x1: "0", x2: "0", y1: "0", y2: "1",
                                            stop { offset: "0%", stop_color: "#c5b8f5", stop_opacity: "0.32" }
                                            stop { offset: "100%", stop_color: "#c5b8f5", stop_opacity: "0.01" }
                                        }
                                    }
                                    for y in [10, 40, 70, 100, 130] {
                                        line { x1: "0", x2: "490", y1: "{y}", y2: "{y}", stroke: "#edf0f2", stroke_dasharray: "4 5" }
                                    }
                                    path { d: "{income_area_path}", fill: "url(#income-fill)" }
                                    path { d: "{expense_area_path}", fill: "url(#expense-fill)" }
                                    path { d: "{income_path}", fill: "none", stroke: "#31a982", stroke_width: "3", stroke_linecap: "round", stroke_linejoin: "round" }
                                    path { d: "{expense_path}", fill: "none", stroke: "#9581d8", stroke_width: "2.5", stroke_linecap: "round", stroke_linejoin: "round" }
                                }
                                }
                            }
                            div { class: "chart-x-labels",
                                span { "Oldest entry" } span { "Newest entry" }
                            }
                        }

                        article { class: "panel categories-panel",
                            div { class: "panel-heading",
                                div { h2 { "Spending breakdown" } p { "Where your money goes" } }
                                button {
                                    class: "more-button",
                                    aria_label: "Open spending insights",
                                    onclick: move |_| active_tab.set("Insights".to_string()),
                                    "···"
                                }
                            }
                            div { class: "donut-wrap",
                                div { class: "donut-chart", style: "{donut_style}",
                                    div { class: "donut-center",
                                        span { "Total spent" }
                                        strong { "{money(expense_total)}" }
                                    }
                                }
                            }
                            div { class: "category-list",
                                div { class: "category-row",
                                    span { class: "category-icon category-housing", "⌂" }
                                    span { class: "category-name", "Housing" }
                                    span { class: "category-amount", "{money(category_totals[0])}" }
                                    span { class: "category-percent", "{category_percentages[0]:.0}%" }
                                }
                                div { class: "category-row",
                                    span { class: "category-icon category-food", "✳" }
                                    span { class: "category-name", "Food & dining" }
                                    span { class: "category-amount", "{money(category_totals[1])}" }
                                    span { class: "category-percent", "{category_percentages[1]:.0}%" }
                                }
                                div { class: "category-row",
                                    span { class: "category-icon category-life", "◇" }
                                    span { class: "category-name", "Lifestyle" }
                                    span { class: "category-amount", "{money(category_totals[2])}" }
                                    span { class: "category-percent", "{category_percentages[2]:.0}%" }
                                }
                                div { class: "category-row",
                                    span { class: "category-icon category-other", "···" }
                                    span { class: "category-name", "Other" }
                                    span { class: "category-amount", "{money(category_totals[3])}" }
                                    span { class: "category-percent", "{category_percentages[3]:.0}%" }
                                }
                            }
                        }
                    }

                    section { class: "lower-grid",
                        article { class: "panel transactions-panel",
                            div { class: "panel-heading transaction-heading",
                                div { h2 { "Recent transactions" } p { "Your latest activity at a glance" } }
                                button { class: "text-button", onclick: move |_| active_tab.set("Transactions".to_string()),
                                    "View all" span { "→" }
                                }
                            }
                            div { class: "transaction-toolbar",
                                div { class: "filter-tabs",
                                    for label in ["All", "Income", "Expenses"] {
                                        button {
                                            class: if filter() == label { "filter-tab active-filter" } else { "filter-tab" },
                                            onclick: move |_| filter.set(label.to_string()),
                                            "{label}"
                                        }
                                    }
                                }
                                label { class: "sort-control",
                                    "Sort"
                                    select {
                                        class: "sort-select",
                                        value: "{sort_by}",
                                        onchange: move |event| sort_by.set(event.value()),
                                        option { value: "Newest", "Newest" }
                                        option { value: "Oldest", "Oldest" }
                                        option { value: "Amount high", "Amount high" }
                                        option { value: "Amount low", "Amount low" }
                                    }
                                }
                            }
                            div { class: "table-head",
                                span { "TRANSACTION" } span { "DATE" } span { "AMOUNT" } span { "" }
                            }
                            div { class: "transaction-list",
                                if visible_transactions.is_empty() {
                                    div { class: "empty-state",
                                        if transaction_count == 0 {
                                            "Belum ada transaksi. Pilih Add transaction untuk mulai."
                                        } else {
                                            "Tidak ada transaksi yang cocok dengan pencarian atau filter."
                                        }
                                    }
                                } else {
                                    for transaction in visible_transactions.iter() {
                                        TransactionRow {
                                            key: "{transaction.id}",
                                            transaction: transaction.clone(),
                                            transactions,
                                            editing_id,
                                            form_name,
                                            form_category,
                                            form_amount,
                                            form_kind,
                                            form_error,
                                            show_modal,
                                        }
                                    }
                                }

                            }
                        }

                        article { class: "panel budget-panel",
                            div { class: "panel-heading",
                                div { h2 { "Monthly budget" } p { "Current month" } }
                                button {
                                    class: "more-button",
                                    aria_label: "Manage monthly budget",
                                    onclick: move |_| active_tab.set("Budgets".to_string()),
                                    "···"
                                }
                            }
                            div { class: "budget-total",
                                strong { "{money(expense_total)}" }
                                span {
                                    if current_budget > 0 {
                                        " of {money(current_budget)}"
                                    } else {
                                        " spent · no budget set"
                                    }
                                }
                            }
                            if current_budget > 0 {
                                div { class: "budget-track",
                                    div { class: "budget-fill", style: "width: {budget_percent:.1}%" }
                                }
                                div { class: "budget-caption",
                                    span { "{budget_percent:.1}% used" }
                                    span { "{money(budget_remaining)} left" }
                                }
                            } else {
                                p { class: "budget-empty", "Set a limit to track spending progress." }
                            }
                            div { class: "budget-divider" }
                            div { class: "budget-tip",
                                div { class: "tip-icon", "✦" }
                                div {
                                    strong {
                                        if expense_total == 0 { "No spending yet" } else { "Spending tracked" }
                                    }
                                    p {
                                        if expense_total == 0 {
                                            "Catat pengeluaran untuk melihat progres anggaran."
                                        } else {
                                            "Angka anggaran mengikuti transaksi pengeluaran yang dicatat."
                                        }
                                    }
                                }
                            }
                            button { class: "budget-link", onclick: move |_| active_tab.set("Budgets".to_string()),
                                "Manage budgets" span { "→" }
                            }
                        }
                    }
                    }

                    if active_tab() == "Transactions" {
                        section { class: "panel route-panel",
                            div { class: "route-panel-heading",
                                div {
                                    h2 { "All transactions" }
                                    p { "{transaction_count} transactions · {money(income_total - expense_total)} net" }
                                }
                                if transaction_count > 0 {
                                    button {
                                        class: "button button-secondary danger-button",
                                        onclick: move |_| confirm_clear.set(true),
                                        "Delete all"
                                    }
                                }
                            }
                            div { class: "transaction-toolbar",
                                div { class: "filter-tabs",
                                    for label in ["All", "Income", "Expenses"] {
                                        button {
                                            class: if filter() == label { "filter-tab active-filter" } else { "filter-tab" },
                                            onclick: move |_| filter.set(label.to_string()),
                                            "{label}"
                                        }
                                    }
                                }
                                label { class: "sort-control",
                                    "Sort"
                                    select {
                                        class: "sort-select",
                                        value: "{sort_by}",
                                        onchange: move |event| sort_by.set(event.value()),
                                        option { value: "Newest", "Newest" }
                                        option { value: "Oldest", "Oldest" }
                                        option { value: "Amount high", "Amount high" }
                                        option { value: "Amount low", "Amount low" }
                                    }
                                }
                            }
                            div { class: "table-head",
                                span { "TRANSACTION" } span { "DATE" } span { "AMOUNT" } span { "ACTIONS" }
                            }
                            div { class: "transaction-list",
                                if visible_transactions.is_empty() {
                                    div { class: "empty-state",
                                        if transaction_count == 0 {
                                            "Belum ada transaksi. Tambahkan transaksi pertama untuk mulai."
                                        } else {
                                            "Tidak ada transaksi yang cocok dengan pencarian atau filter."
                                        }
                                    }
                                } else {
                                    for transaction in visible_transactions.iter() {
                                        TransactionRow {
                                            key: "{transaction.id}",
                                            transaction: transaction.clone(),
                                            transactions,
                                            editing_id,
                                            form_name,
                                            form_category,
                                            form_amount,
                                            form_kind,
                                            form_error,
                                            show_modal,
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if active_tab() == "Budgets" {
                        section { class: "panel route-panel budget-route",
                            div { class: "route-panel-heading",
                                div {
                                    h2 { "Monthly budget" }
                                    p { "Set a monthly spending limit and track it against your expenses." }
                                }
                            }
                            div { class: "budget-total",
                                strong { "{money(expense_total)}" }
                                span {
                                    if current_budget > 0 {
                                        " of {money(current_budget)}"
                                    } else {
                                        " spent this month"
                                    }
                                }
                            }
                            if current_budget > 0 {
                                div { class: "budget-track",
                                    div { class: "budget-fill", style: "width: {budget_percent:.1}%" }
                                }
                                div { class: "budget-caption",
                                    span { "{budget_percent:.1}% used" }
                                    span { "{money(budget_remaining)} left" }
                                }
                            }
                            form { class: "budget-form",
                                onsubmit: move |event| {
                                    event.prevent_default();
                                    match parse_cents(&budget_input()) {
                                        Some(amount) if amount > 0 => {
                                            budget_limit.set(amount);
                                            budget_error.set(String::new());
                                        }
                                        _ => budget_error.set("Masukkan anggaran lebih besar dari nol.".to_string()),
                                    }
                                },
                                label { class: "form-label", "Monthly limit"
                                    div { class: "amount-input-wrap",
                                        span { "$" }
                                        input {
                                            class: "form-input amount-input",
                                            r#type: "number",
                                            min: "0.01",
                                            step: "0.01",
                                            placeholder: "e.g. 2500.00",
                                            value: "{budget_input}",
                                            oninput: move |event| budget_input.set(event.value())
                                        }
                                    }
                                }
                                button { class: "button button-primary", r#type: "submit", "Save budget" }
                            }
                            if !budget_error().is_empty() {
                                p { class: "form-error", "{budget_error}" }
                            }
                        }
                    }

                    if active_tab() == "Insights" {
                        section { class: "panel route-panel",
                            div { class: "route-panel-heading",
                                div {
                                    h2 { "Spending insights" }
                                    p { "A breakdown based on the transactions you have recorded." }
                                }
                            }
                            if expense_total == 0 {
                                div { class: "empty-state insight-empty",
                                    "Tambahkan transaksi pengeluaran untuk melihat analisis kategori."
                                }
                            } else {
                                div { class: "insight-grid",
                                    for (index, label) in ["Housing", "Food & dining", "Lifestyle", "Other"].iter().enumerate() {
                                        article { class: "insight-card",
                                            span { class: "insight-label", "{label}" }
                                            strong { "{money(category_totals[index])}" }
                                            span { class: "insight-percent", "{category_percentages[index]:.0}% dari pengeluaran" }
                                            div { class: "budget-track",
                                                div {
                                                    class: "budget-fill",
                                                    style: "width: {category_percentages[index]:.1}%",
                                                }
                                            }
                                        }
                                    }
                                }
                                p { class: "insight-summary",
                                    "Total pengeluaran tercatat: {money(expense_total)}. "
                                    "Saldo bersih transaksi: {money(income_total - expense_total)}."
                                }
                            }
                        }
                    }

                    if active_tab() == "Settings" {
                        section { class: "panel route-panel",
                            div { class: "route-panel-heading",
                                div { h2 { "Settings" } p { "Personalize your Pocket Ledger workspace." } }
                            }
                            form { class: "settings-form",
                                onsubmit: move |event| {
                                    event.prevent_default();
                                    let name = profile_input().trim().to_string();
                                    if !name.is_empty() {
                                        profile_name.set(name);
                                    }
                                },
                                label { class: "form-label", "Display name"
                                    input {
                                        class: "form-input",
                                        value: "{profile_input}",
                                        oninput: move |event| profile_input.set(event.value())
                                    }
                                }
                                button { class: "button button-primary", r#type: "submit", "Save profile" }
                            }
                            p { class: "settings-note", "Transactions are currently stored in this session and reset when the app reloads." }
                        }
                    }

                    if active_tab() == "Help center" {
                        section { class: "panel route-panel",
                            div { class: "route-panel-heading",
                                div { h2 { "Help center" } p { "Quick answers about managing your finances." } }
                            }
                            div { class: "help-item",
                                strong { "How do I add an income or expense?" }
                                p { "Select Add transaction, choose Income or Expense, enter a description and amount, then save." }
                            }
                            div { class: "help-item",
                                strong { "Can I edit or remove a transaction?" }
                                p { "Open Transactions and use the edit or delete buttons beside the transaction." }
                            }
                            div { class: "help-item",
                                strong { "Where do my transactions go?" }
                                p { "This starter stores transactions in memory for the current app session; persistent storage is not configured yet." }
                            }
                        }
                    }

                    footer { class: "page-footer",
                        span { "Made for a clearer financial future." }
                        span { "Stored in this session" span { class: "secure-dot", "●" } }
                    }
                }
            }
        }

        if show_modal() {
            div { class: "modal-backdrop", onclick: move |_| show_modal.set(false),
                div { class: "transaction-modal", onclick: move |event| event.stop_propagation(),
                    div { class: "modal-heading",
                        div {
                            h2 {
                                if editing_id().is_some() { "Edit transaction" } else { "Add transaction" }
                            }
                            p { "Keep your finances up to date." }
                        }
                        button { class: "modal-close", onclick: move |_| show_modal.set(false), "×" }
                    }
                    div { class: "kind-switch",
                        button { class: if !form_kind() { "kind-option selected-kind" } else { "kind-option" },
                            onclick: move |_| form_kind.set(false), "Expense"
                        }
                        button { class: if form_kind() { "kind-option selected-kind" } else { "kind-option" },
                            onclick: move |_| form_kind.set(true), "Income"
                        }
                    }

                    form {
                        onsubmit: move |event| {
                            event.prevent_default();
                            let name = form_name().trim().to_string();
                            let Some(amount_cents) = parse_cents(&form_amount()) else {
                                form_error.set("Enter an amount with no more than two decimal places.".to_string());
                                return;
                            };
                            if name.is_empty() || amount_cents <= 0 {
                                form_error.set("Enter a description and an amount greater than zero.".to_string());
                                return;
                            }
                            let income = form_kind();
                            let category = form_category();
                            let mut updated = transactions();
                            if let Some(id) = editing_id() {
                                if let Some(transaction) = updated.iter_mut().find(|transaction| transaction.id == id) {
                                    transaction.name = name.clone();
                                    transaction.category = category.clone();
                                    transaction.amount_cents = amount_cents;
                                    transaction.income = income;
                                    transaction.initials = name.chars().take(2).collect::<String>().to_uppercase();
                                    transaction.color = if income { "#e5f5ee".to_string() } else { "#f0ebff".to_string() };
                                }
                            } else {
                                let id = next_transaction_id();
                                next_transaction_id.set(id.saturating_add(1));
                                updated.insert(0, Transaction {
                                    id,
                                    initials: name.chars().take(2).collect::<String>().to_uppercase(),
                                    name,
                                    category,
                                    date: "Today".to_string(),
                                    amount_cents,
                                    income,
                                    color: if income { "#e5f5ee".to_string() } else { "#f0ebff".to_string() },
                                });
                            }
                            transactions.set(updated);
                            editing_id.set(None);
                            form_name.set(String::new());
                            form_amount.set(String::new());
                            form_error.set(String::new());
                            show_modal.set(false);
                        },
                        label { class: "form-label", "Description"
                            input {
                                class: "form-input",
                                placeholder: "e.g. Grocery shopping",
                                required: true,
                                value: "{form_name}",
                                oninput: move |event| form_name.set(event.value())
                            }
                        }
                        div { class: "form-row",
                            label { class: "form-label", "Amount"
                                div { class: "amount-input-wrap",
                                    span { "$" }
                                    input {
                                        class: "form-input amount-input",
                                        r#type: "number",
                                        min: "0.01",
                                        step: "0.01",
                                        placeholder: "0.00",
                                        required: true,
                                        value: "{form_amount}",
                                        oninput: move |event| form_amount.set(event.value())
                                    }
                                }
                            }
                            label { class: "form-label", "Category"
                                select {
                                    class: "form-input",
                                    value: "{form_category}",
                                    onchange: move |event| form_category.set(event.value()),
                                    option { value: "Lifestyle", "Lifestyle" }
                                    option { value: "Food & dining", "Food & dining" }
                                    option { value: "Transport", "Transport" }
                                    option { value: "Entertainment", "Entertainment" }
                                    option { value: "Housing", "Housing" }
                                    option { value: "Salary", "Salary" }
                                    option { value: "Other", "Other" }
                                }
                            }
                        }
                        if !form_error().is_empty() {
                            p { class: "form-error", "{form_error}" }
                        }
                        div { class: "modal-actions",
                            button { class: "button button-secondary", r#type: "button", onclick: move |_| show_modal.set(false), "Cancel" }
                            button { class: "button button-primary", r#type: "submit",
                                if editing_id().is_some() { "Save changes" } else { "Save transaction" }
                            }
                        }
                    }
                }
            }
        }

        if confirm_clear() {
            div { class: "modal-backdrop", onclick: move |_| confirm_clear.set(false),
                div { class: "transaction-modal confirm-modal", onclick: move |event| event.stop_propagation(),
                    div { class: "modal-heading",
                        div {
                            h2 { "Delete all transactions?" }
                            p { "This will remove all {transaction_count} transactions from this session." }
                        }
                        button { class: "modal-close", onclick: move |_| confirm_clear.set(false), "×" }
                    }
                    div { class: "modal-actions",
                        button { class: "button button-secondary", onclick: move |_| confirm_clear.set(false), "Cancel" }
                        button {
                            class: "button button-danger",
                            onclick: move |_| {
                                transactions.set(Vec::new());
                                next_transaction_id.set(1);
                                filter.set("All".to_string());
                                search.set(String::new());
                                confirm_clear.set(false);
                            },
                            "Delete all"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn TransactionRow(
    transaction: Transaction,
    mut transactions: Signal<Vec<Transaction>>,
    mut editing_id: Signal<Option<u64>>,
    mut form_name: Signal<String>,
    mut form_category: Signal<String>,
    mut form_amount: Signal<String>,
    mut form_kind: Signal<bool>,
    mut form_error: Signal<String>,
    mut show_modal: Signal<bool>,
) -> Element {
    let transaction_id = transaction.id;
    let edit_name = transaction.name.clone();
    let edit_category = transaction.category.clone();
    let edit_amount = format!("{:.2}", transaction.amount_cents as f64 / 100.0);
    let edit_income = transaction.income;

    rsx! {
        div { class: "transaction-row",
            div { class: "transaction-main",
                div { class: "transaction-avatar", style: "background: {transaction.color}", "{transaction.initials}" }
                div { class: "transaction-copy",
                    strong { "{transaction.name}" }
                    span { "{transaction.category}" }
                }
            }
            span { class: "transaction-date", "{transaction.date}" }
            span { class: if transaction.income { "transaction-amount amount-income" } else { "transaction-amount" },
                "{money(transaction.amount_cents)}"
            }
            div { class: "row-actions",
                button {
                    class: "row-action",
                    aria_label: "Edit transaction",
                    onclick: move |_| {
                        editing_id.set(Some(transaction_id));
                        form_name.set(edit_name.clone());
                        form_category.set(edit_category.clone());
                        form_amount.set(edit_amount.clone());
                        form_kind.set(edit_income);
                        form_error.set(String::new());
                        show_modal.set(true);
                    },
                    "✎"
                }
                button {
                    class: "row-action delete-action",
                    aria_label: "Delete transaction",
                    onclick: move |_| {
                        let mut updated = transactions();
                        updated.retain(|entry| entry.id != transaction_id);
                        transactions.set(updated);
                    },
                    "×"
                }
            }
        }
    }
}

fn transaction_amount_path(transactions: &[Transaction], income: bool) -> String {
    let mut ordered: Vec<&Transaction> = transactions.iter().collect();
    ordered.sort_by_key(|transaction| transaction.id);
    if !ordered
        .iter()
        .any(|transaction| transaction.income == income)
    {
        return String::new();
    }

    let max_amount = ordered
        .iter()
        .map(|transaction| transaction.amount_cents)
        .max()
        .unwrap_or(1) as f64;
    let denominator = (ordered.len() - 1).max(1) as f64;
    let mut has_point = false;
    ordered
        .iter()
        .enumerate()
        .filter(|(_, transaction)| transaction.income == income)
        .map(|(index, transaction)| {
            let x = if ordered.len() == 1 {
                245.0
            } else {
                index as f64 * 490.0 / denominator
            };
            let y = 130.0 - transaction.amount_cents as f64 / max_amount * 110.0;
            let command = if has_point { "L" } else { "M" };
            has_point = true;
            format!("{command} {x:.1} {y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn money(cents: i64) -> String {
    let absolute_cents = cents.unsigned_abs();
    let dollars = absolute_cents / 100;
    let remainder = absolute_cents % 100;
    let mut grouped = String::new();
    for (index, digit) in dollars.to_string().chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    let dollars = grouped.chars().rev().collect::<String>();
    format!(
        "{}${dollars}.{remainder:02}",
        if cents < 0 { "-" } else { "" }
    )
}

fn parse_cents(value: &str) -> Option<i64> {
    let value = value.trim();
    let (dollars, cents) = value.split_once('.').unwrap_or((value, ""));
    if dollars.is_empty()
        || !dollars.bytes().all(|byte| byte.is_ascii_digit())
        || cents.len() > 2
        || !cents.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    let dollars = dollars.parse::<i64>().ok()?;
    let cents = match cents.len() {
        0 => 0,
        1 => cents.parse::<i64>().ok()? * 10,
        _ => cents.parse::<i64>().ok()?,
    };
    dollars.checked_mul(100)?.checked_add(cents)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_money_to_cents_without_rounding() {
        assert_eq!(parse_cents("12"), Some(1_200));
        assert_eq!(parse_cents("12.3"), Some(1_230));
        assert_eq!(parse_cents("12.34"), Some(1_234));
        assert_eq!(parse_cents("12.345"), None);
        assert_eq!(parse_cents("-2.00"), None);
    }

    #[test]
    fn formats_negative_balances_with_sign_before_currency() {
        assert_eq!(money(-1_550), "-$15.50");
    }

    #[test]
    fn cash_flow_path_is_empty_without_matching_transactions() {
        assert!(transaction_amount_path(&[], false).is_empty());
    }

    #[test]
    fn cash_flow_paths_share_one_amount_scale_and_entry_order() {
        let transactions = vec![
            Transaction {
                id: 1,
                name: "Pay".to_string(),
                category: "Salary".to_string(),
                date: "Today".to_string(),
                amount_cents: 10_000,
                income: true,
                initials: "P".to_string(),
                color: String::new(),
            },
            Transaction {
                id: 2,
                name: "Meal".to_string(),
                category: "Food".to_string(),
                date: "Today".to_string(),
                amount_cents: 5_000,
                income: false,
                initials: "M".to_string(),
                color: String::new(),
            },
            Transaction {
                id: 3,
                name: "Gift".to_string(),
                category: "Other".to_string(),
                date: "Today".to_string(),
                amount_cents: 2_500,
                income: true,
                initials: "G".to_string(),
                color: String::new(),
            },
        ];

        assert_eq!(
            transaction_amount_path(&transactions, true),
            "M 0.0 20.0 L 490.0 102.5"
        );
        assert_eq!(
            transaction_amount_path(&transactions, false),
            "M 245.0 75.0"
        );
    }
}
