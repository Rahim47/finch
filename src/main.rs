// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::error::Error;

use slint::ToSharedString;

slint::include_modules!();

const RENTPER: f64 = 0.2;
const UTILITIESPER: f64 = 0.0381;
const CREDITCARDPER: f64 = 0.2727;
const SAVINGSPER: f64 = 0.1818;
const MAINTENANCEPER: f64 = 0.0412;
const REMAININGPER: f64 =
    1.0 - (RENTPER + UTILITIESPER + CREDITCARDPER + SAVINGSPER + MAINTENANCEPER);

fn main() -> Result<(), Box<dyn Error>> {
    let ui = AppWindow::new()?;

    ui.on_calculate_income({
        let ui_handle = ui.as_weak();
        move |income| {
            let ui = ui_handle.unwrap();
            // let num: f64 = income.trim().parse().unwrap();
            match income.trim().parse::<f64>() {
                Ok(num)=>{
                    let rent: f64 = num * RENTPER;
                    let utilities: f64 = num * UTILITIESPER;
                    let credit_card: f64 = num * CREDITCARDPER;
                    let savings: f64 = num * SAVINGSPER;
                    let maintenance: f64 = num * MAINTENANCEPER;
                    let remaining: f64 = num * REMAININGPER;
                    //
                    let results = format!("Rent: {:.2}\nUtilities: {:.2}\nCredit Card: {:.2}\nMaintenance: {:.2}\nSavings: {:.2}\nRemaining: {:.2}",{rent},{utilities},{credit_card},{maintenance},{savings},{remaining});
                    ui.set_result(results.into());
                }
                Err(e) => {
                    ui.set_result("".into());
                    ui.set_error_message(format!("Error: {}",e).to_shared_string());
                    ui.set_has_error(true);
                    eprintln!("Invalid income value '{}': {}", income, e);
                }
            }

       }
    });

    ui.run()?;

    Ok(())
}
