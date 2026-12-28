# The ubiquitous language

| Word | What it means |
|---|---|
| Account Records | The records of every account, by the name of the account, which the actor owns. |
| Account Request | The request the actor received last. |
| Actor | The task that owns the records of the accounts and changes them one request after the other. |
| Actor Absence | The error when the actor that owns the records has ended. |
| Ledger Infrastructure Account Repository Memory | The crate ledger_infrastructure_account_repository_memory, the repository of the accounts of the ledger in memory. |
| Request | A posting sent to the actor, with the sender the actor answers through. |
| Request Capacity | The count of the requests that wait for the actor before a sender waits itself. |
| Request Receiver | The end of the channel the actor receives its requests from. |
| Request Sender | The end of the channel a repository sends its requests into. |
| Response | The record the actor answers a request with. |
| Response Receiver | The end of the channel a repository receives the response from. |
| Response Sender | The end of the channel the actor sends the response into. |
| Runtime | The runtime of tokio the actor runs on. |
