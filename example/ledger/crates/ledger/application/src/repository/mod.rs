use domain_driven_design_core::port::DrivenPort;
use domain_driven_design_core::repository::Repository;
use ledger_core_account::Account;

pub trait AccountRepository: Repository<Account> + DrivenPort {}
