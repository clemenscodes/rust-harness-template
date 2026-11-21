use products_ledger_core_account::Account;
use stack_domain_driven_design_core::port::DrivenPort;
use stack_domain_driven_design_core::repository::Repository;

pub trait AccountRepository: Repository<Account> + DrivenPort {}
