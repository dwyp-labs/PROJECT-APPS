use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
struct Transaction {
    name: String,
    category: String,
    date: String,
    amount_cents: i64,
    income: bool,
    initials: String,
    color: String,
}

fn main() {
    dioxus::launch(App);
}

fn App() -> Element {
    let mut transactions = use_signal(sample_transactions);
    let mut active_tab = use_signal(|| "Overview".to_string());
    let mut range = use_signal(|| "Month".to_string());
    let mut filter = use_signal(|| "All".to_string());
    let mut search = use_signal(String::new);
    let mut show_modal = use_signal(|| false);
    let mut form_name = use_signal(String::new);
    let mut form_category = use_signal(|| "Lifestyle".to_string());
    let mut form_amount = use_signal(String::new);
    let mut form_kind = use_signal(|| false);
    let mut form_error = use_signal(String::new);

    let all_transactions = transactions();
    let transaction_count = all_transactions.len();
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
    let balance = 5_000_000 + income_total - expense_total;
    let category_totals = [
        all_transactions.iter().filter(|t| !t.income && t.category == "Housing").map(|t| t.amount_cents).sum::<i64>(),
        all_transactions.iter().filter(|t| !t.income && t.category == "Food & dining").map(|t| t.amount_cents).sum::<i64>(),
        all_transactions.iter().filter(|t| !t.income && t.category == "Lifestyle").map(|t| t.amount_cents).sum::<i64>(),
        all_transactions
            .iter()
            .filter(|t| !t.income && !["Housing", "Food & dining", "Lifestyle"].contains(&t.category.as_str()))
            .map(|t| t.amount_cents)
            .sum::<i64>(),
    ];
    let category_percentages = category_totals.map(|amount| {
        if expense_total == 0 { 0.0 } else { amount as f64 * 100.0 / expense_total as f64 }
    });
    let donut_style = format!(
        "background: conic-gradient(#67bd96 0 {0:.1}%, #d2c4f0 {0:.1}% {1:.1}%, #efbd98 {1:.1}% {2:.1}%, #a8c6df {2:.1}% 100%)",
        category_percentages[0],
        category_percentages[0] + category_percentages[1],
        category_percentages[0] + category_percentages[1] + category_percentages[2],
    );
    let savings_rate = if income_total == 0 {
        0.0
    } else {
        (income_total - expense_total) as f64 * 100.0 / income_total as f64
    };
    let savings_progress = savings_rate.max(0.0).min(100.0);
    let budget_cents = 285_000;
    let budget_percent = (expense_total as f64 * 100.0 / budget_cents as f64).min(100.0);
    let budget_remaining = (budget_cents - expense_total).max(0);
    let query = search().to_lowercase();
    let visible_transactions: Vec<Transaction> = all_transactions
        .into_iter()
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
    let chart_path = match range().as_str() {
        "Week" => "M0 104 C35 94 46 64 82 75 S125 103 162 71 S207 77 244 52 S289 61 326 36 S371 53 408 28 S453 39 490 16",
        "Year" => "M0 98 C35 83 46 102 82 66 S125 86 162 52 S207 70 244 39 S289 54 326 20 S371 41 408 14 S453 23 490 8",
        _ => "M0 100 C35 93 47 70 82 79 S125 97 162 63 S207 76 244 47 S289 68 326 33 S371 46 408 22 S453 34 490 10",
    };

    rsx! {
        document::Stylesheet { href: asset!("/assets/main.css") }
        div { class: "app-shell",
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
                        strong { "Jordan Davis" }
                        span { "Free plan" }
                    }
                    span { class: "profile-more", "···" }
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
                        button { class: "icon-button notification-button", aria_label: "Notifications",
                            "♧"
                            span { class: "notification-dot" }
                        }
                        div { class: "topbar-divider" }
                        button { class: "avatar topbar-avatar", "JD" }
                    }
                }

                div { class: "page-content",
                    section { class: "page-heading",
                        div {
                            p { class: "eyebrow", "SAMPLE DATA · OCTOBER 2024" }
                            h1 { "Good morning, Jordan " span { class: "wave", "✦" } }
                            p { class: "page-subtitle", "Here's what's happening with your money today." }
                        }
                        button { class: "button button-primary", onclick: move |_| {
                            form_error.set(String::new());
                            show_modal.set(true);
                        },
                            span { class: "button-plus", "+" } "Add transaction"
                        }
                    }

                    section { class: "summary-grid",
                        article { class: "summary-card balance-card",
                            div { class: "summary-top",
                                span { class: "summary-label", "Total balance" }
                                span { class: "summary-icon balance-icon", "◈" }
                            }
                            div { class: "summary-value", "{money(balance)}" }
                            div { class: "summary-foot",
                                span { class: "trend positive", "↗ 12.8%" }
                                span { "vs. last month" }
                            }
                            div { class: "balance-sparkline",
                                svg { view_box: "0 0 168 48", preserve_aspect_ratio: "none",
                                    path { d: "M0 39 C20 36 24 24 42 29 S63 38 78 21 S103 27 119 13 S143 23 168 4", fill: "none", stroke: "currentColor", stroke_width: "2.5", stroke_linecap: "round" }
                                }
                            }
                        }
                        article { class: "summary-card",
                            div { class: "summary-top",
                                span { class: "summary-label", "Income" }
                                span { class: "summary-icon income-icon", "↓" }
                            }
                            div { class: "summary-value", "{money(income_total)}" }
                            div { class: "summary-foot",
                                span { class: "trend positive", "↗ 8.2%" }
                                span { "vs. last month" }
                            }
                            div { class: "mini-bars income-bars",
                                for (index, height) in [24, 34, 28, 44, 37, 51, 42, 59, 49, 64, 56, 70].iter().enumerate() {
                                    span { key: "{index}", style: "height: {height}px" }
                                }
                            }
                        }
                        article { class: "summary-card",
                            div { class: "summary-top",
                                span { class: "summary-label", "Expenses" }
                                span { class: "summary-icon expense-icon", "↑" }
                            }
                            div { class: "summary-value", "{money(expense_total)}" }
                            div { class: "summary-foot",
                                span { class: "trend negative", "↘ 4.3%" }
                                span { "vs. last month" }
                            }
                            div { class: "mini-bars expense-bars",
                                for (index, height) in [40, 55, 33, 47, 28, 52, 39, 61, 43, 52, 35, 44].iter().enumerate() {
                                    span { key: "{index}", style: "height: {height}px" }
                                }
                            }
                        }
                        article { class: "summary-card savings-card",
                            div { class: "summary-top",
                                span { class: "summary-label", "Savings rate" }
                                span { class: "summary-icon savings-icon", "✳" }
                            }
                            div { class: "summary-value", "{savings_rate:.1}%" }
                            div { class: "summary-foot",
                                span { class: "trend positive", "↗ 3.1%" }
                                span { "vs. last month" }
                            }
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
                                    p { "Track your income and spending over time" }
                                }
                                div { class: "range-tabs",
                                    for label in ["Week", "Month", "Year"] {
                                        button {
                                            class: if range() == label { "range-tab selected" } else { "range-tab" },
                                            onclick: move |_| range.set(label.to_string()),
                                            "{label}"
                                        }
                                    }
                                }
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
                                div { class: "chart-y-labels",
                                    span { "$8k" } span { "$6k" } span { "$4k" } span { "$2k" } span { "$0" }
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
                                    path { d: "M0 102 C30 94 50 91 82 75 S127 88 163 66 S203 78 244 50 S285 68 326 38 S368 53 408 25 S457 31 490 12 L490 140 L0 140 Z", fill: "url(#income-fill)" }
                                    path { d: "M0 121 C34 119 47 112 82 116 S126 109 163 113 S204 103 244 108 S284 96 326 103 S368 90 408 97 S455 85 490 89 L490 140 L0 140 Z", fill: "url(#expense-fill)" }
                                    path { d: "{chart_path}", fill: "none", stroke: "#31a982", stroke_width: "3", stroke_linecap: "round" }
                                    path { d: "M0 121 C34 119 47 112 82 116 S126 109 163 113 S204 103 244 108 S284 96 326 103 S368 90 408 97 S455 85 490 89", fill: "none", stroke: "#9581d8", stroke_width: "2.5", stroke_linecap: "round" }
                                    circle { cx: "490", cy: "10", r: "4.5", fill: "#31a982", stroke: "white", stroke_width: "2" }
                                }
                            }
                            div { class: "chart-x-labels",
                                span { "Oct 01" } span { "Oct 05" } span { "Oct 10" } span { "Oct 15" } span { "Oct 20" }
                            }
                        }

                        article { class: "panel categories-panel",
                            div { class: "panel-heading",
                                div { h2 { "Spending breakdown" } p { "Where your money goes" } }
                                button { class: "more-button", "···" }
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
                                button { class: "sort-button", "⇅" " Sort by" }
                            }
                            div { class: "table-head",
                                span { "TRANSACTION" } span { "DATE" } span { "AMOUNT" } span { "" }
                            }
                            div { class: "transaction-list",
                                if visible_transactions.is_empty() {
                                    div { class: "empty-state", "No transactions match your search." }
                                } else {
                                    for (index, transaction) in visible_transactions.iter().enumerate() {
                                        div { class: "transaction-row", key: "{index}",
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
                                            button { class: "row-more", aria_label: "More options", "···" }
                                        }
                                    }
                                }
                            }
                        }

                        article { class: "panel budget-panel",
                            div { class: "panel-heading",
                                div { h2 { "Monthly budget" } p { "October 2024" } }
                                button { class: "more-button", "···" }
                            }
                            div { class: "budget-total",
                                strong { "{money(expense_total)}" }
                                span { " of {money(budget_cents)}" }
                            }
                            div { class: "budget-track",
                                div { class: "budget-fill", style: "width: {budget_percent:.1}%" }
                            }
                            div { class: "budget-caption",
                                span { "{budget_percent:.1}% used" }
                                span { "{money(budget_remaining)} left" }
                            }
                            div { class: "budget-divider" }
                            div { class: "budget-tip",
                                div { class: "tip-icon", "✦" }
                                div {
                                    strong { "Looking good!" }
                                    p { "You're spending 12% less than last month. Keep it up!" }
                                }
                            }
                            button { class: "budget-link", onclick: move |_| active_tab.set("Budgets".to_string()),
                                "Manage budgets" span { "→" }
                            }
                        }
                    }
                    footer { class: "page-footer",
                        span { "Made for a clearer financial future." }
                        span { "Your data is private and secure" span { class: "secure-dot", "●" } }
                    }
                }
            }
        }

        if show_modal() {
            div { class: "modal-backdrop", onclick: move |_| show_modal.set(false),
                div { class: "transaction-modal", onclick: move |event| event.stop_propagation(),
                    div { class: "modal-heading",
                        div { h2 { "Add transaction" } p { "Keep your finances up to date." } }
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
                            let mut updated = transactions();
                            updated.insert(0, Transaction {
                                initials: name.chars().take(2).collect::<String>().to_uppercase(),
                                name,
                                category: form_category(),
                                date: "Today".to_string(),
                                amount_cents,
                                income,
                                color: if income { "#e5f5ee".to_string() } else { "#f0ebff".to_string() },
                            });
                            transactions.set(updated);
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
                            button { class: "button button-primary", r#type: "submit", "Save transaction" }
                        }
                    }
                }
            }
        }
    }
}

fn sample_transactions() -> Vec<Transaction> {
    vec![
        Transaction {
            name: "Whole Foods Market".to_string(),
            category: "Food & dining".to_string(),
            date: "Today, 10:42 AM".to_string(),
            amount_cents: 8_640,
            income: false,
            initials: "W".to_string(),
            color: "#eaf6ed".to_string(),
        },
        Transaction {
            name: "Apartment rent".to_string(),
            category: "Housing".to_string(),
            date: "Today, 9:15 AM".to_string(),
            amount_cents: 124_000,
            income: false,
            initials: "H".to_string(),
            color: "#e9f4ed".to_string(),
        },
        Transaction {
            name: "Monthly salary".to_string(),
            category: "Income · Acme Inc.".to_string(),
            date: "Oct 20, 2024".to_string(),
            amount_cents: 425_000,
            income: true,
            initials: "A".to_string(),
            color: "#e4f5ef".to_string(),
        },
        Transaction {
            name: "Netflix subscription".to_string(),
            category: "Entertainment".to_string(),
            date: "Oct 19, 2024".to_string(),
            amount_cents: 1_599,
            income: false,
            initials: "N".to_string(),
            color: "#fceaea".to_string(),
        },
        Transaction {
            name: "Uber trip".to_string(),
            category: "Transport".to_string(),
            date: "Oct 18, 2024".to_string(),
            amount_cents: 2_450,
            income: false,
            initials: "U".to_string(),
            color: "#eeeeef".to_string(),
        },
        Transaction {
            name: "Dinner with friends".to_string(),
            category: "Food & dining".to_string(),
            date: "Oct 18, 2024".to_string(),
            amount_cents: 18_000,
            income: false,
            initials: "D".to_string(),
            color: "#f8eee4".to_string(),
        },
        Transaction {
            name: "Freelance project".to_string(),
            category: "Income · Design".to_string(),
            date: "Oct 17, 2024".to_string(),
            amount_cents: 192_500,
            income: true,
            initials: "F".to_string(),
            color: "#fff2df".to_string(),
        },
        Transaction {
            name: "Coffee & Co.".to_string(),
            category: "Food & dining".to_string(),
            date: "Oct 16, 2024".to_string(),
            amount_cents: 680,
            income: false,
            initials: "C".to_string(),
            color: "#f8eee4".to_string(),
        },
        Transaction {
            name: "Bookshop".to_string(),
            category: "Lifestyle".to_string(),
            date: "Oct 15, 2024".to_string(),
            amount_cents: 2_850,
            income: false,
            initials: "B".to_string(),
            color: "#efebfb".to_string(),
        },
        Transaction {
            name: "New jacket".to_string(),
            category: "Lifestyle".to_string(),
            date: "Oct 15, 2024".to_string(),
            amount_cents: 20_000,
            income: false,
            initials: "J".to_string(),
            color: "#efebfb".to_string(),
        },
        Transaction {
            name: "Electricity bill".to_string(),
            category: "Utilities".to_string(),
            date: "Oct 14, 2024".to_string(),
            amount_cents: 6_240,
            income: false,
            initials: "E".to_string(),
            color: "#e8f2f8".to_string(),
        },
        Transaction {
            name: "Home supplies".to_string(),
            category: "Other".to_string(),
            date: "Oct 13, 2024".to_string(),
            amount_cents: 10_549,
            income: false,
            initials: "H".to_string(),
            color: "#e8f2f8".to_string(),
        },
    ]
}

fn money(cents: i64) -> String {
    let dollars = cents / 100;
    let remainder = cents.abs() % 100;
    let mut grouped = String::new();
    for (index, digit) in dollars.to_string().chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    let dollars = grouped.chars().rev().collect::<String>();
    format!("${dollars}.{remainder:02}")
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
