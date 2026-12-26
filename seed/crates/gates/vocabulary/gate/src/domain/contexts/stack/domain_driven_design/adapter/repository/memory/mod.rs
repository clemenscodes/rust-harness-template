use crate::domain::foreign_languages::standard_library::StandardLibrary;
use ::gates_vocabulary_language_core_foreign_name::ForeignName;
use ::gates_vocabulary_language_core_language::TermText;
use ::gates_vocabulary_language_core_languages::LanguagesError;
use ::gates_vocabulary_language_core_languages::contexts::Context;
use ::stack_domain_driven_design_core::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub(crate) struct StackDomainDrivenDesignAdapterRepositoryMemoryContext;

impl Layer for StackDomainDrivenDesignAdapterRepositoryMemoryContext {
    type Layer = DomainLayer;
}

impl StackDomainDrivenDesignAdapterRepositoryMemoryContext {
    const DIRECTORY_NAME: &'static str = "stack/domain_driven_design/adapter/repository/memory";

    const TERM_TEXTS: &'static [TermText] = &[
        {
            let spelling: &[&str] = &["Memory", "Repository", "Error"];
            let definition = "The error of the repository in memory: a request that cannot reach its actor, or a response the actor does not send.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Repository"];
            let definition = "The repository in memory of the aggregates of one kind: the handle of an actor that keeps them under their identities.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Request"];
            let definition = "A request to the actor of a repository: a change of its aggregates and the sending end of the channel of its response.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Response"];
            let definition = "The outcome the actor of a repository sends back for a request.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Request", "Change"];
            let definition = "Send a change of the aggregates to the actor of a repository and await its response.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Modify", "Aggregates"];
            let definition = "Change the aggregates an actor of a repository keeps and send the outcome back.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Aggregate", "Change"];
            let definition = "A change of the aggregates the actor of a repository keeps, boxed so a request can contain it.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Aggregate", "Read"];
            let definition = "The change that reads an aggregate and leaves it as it is.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Aggregate", "Addition"];
            let definition = "The change that adds an aggregate under a free identity.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Aggregate", "Save"];
            let definition = "The change that saves an aggregate under its identity.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Aggregate", "Deletion"];
            let definition = "The change that removes an aggregate under its identity.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Aggregate", "Request"];
            let definition = "A request to the actor of a repository about its aggregates.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Request", "Capacity"];
            let definition = "How many requests the channel of a repository buffers before a sender waits.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Request", "Sender"];
            let definition = "The sending end of the channel of the requests of a repository.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Request", "Receiver"];
            let definition = "The receiving end of the channel of the requests of a repository, which its actor keeps.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Request", "Outcome"];
            let definition = "The outcome of sending a request to the actor of a repository.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Response", "Sender"];
            let definition = "The sending end of the channel of the response to one request.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Response", "Receiver"];
            let definition = "The receiving end of the channel of the response to one request.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Stored", "Aggregate"];
            let definition = "The aggregate a repository keeps under its identity.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Maybe", "Stored", "Aggregate"];
            let definition = "The aggregate a repository keeps under an identity, or nothing where it keeps none, before an absence makes the nothing an error.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Spawner"];
            let definition = "What spawns the task of the actor of a repository on the runtime of its platform.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Spawn", "Task"];
            let definition = "Spawn the task of an actor on the runtime of its platform.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Task"];
            let definition = "The task of the actor of a repository.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Task", "Handle"];
            let definition = "The handle of a spawned task, which the actor drops because the task ends with its last request sender.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Runtime", "Handle"];
            let definition = "The handle of the runtime of tokio the actor of a repository runs on.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Actor"];
            let definition = "The task that keeps the aggregates of a repository and the receiving end of its requests.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Compose", "Aggregate", "Read"];
            let definition = "Compose the change that reads the aggregate of one identity.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Compose", "Aggregates", "Read"];
            let definition = "Compose the change that reads the aggregates of a list of identities.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Compose", "Aggregate", "Addition"];
            let definition = "Compose the change that adds an aggregate under a free identity.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Compose", "Aggregate", "Save"];
            let definition = "Compose the change that saves an aggregate under its identity.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Compose", "Aggregate", "Change"];
            let definition = "Compose the change that applies the command of a dispatch to the aggregate of its identity.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Compose", "Aggregate", "Deletion"];
            let definition = "Compose the change that removes the aggregate of one identity.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Aggregates", "Read"];
            let definition = "The change that reads the aggregates of a list of identities.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Block", "Change"];
            let definition = "Send a change of the aggregates to the actor of a repository and block the thread until its response arrives.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Aggregate", "Identity"];
            let definition = "The identity of the aggregate a change reads or removes.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Aggregate", "Identities"];
            let definition = "The identities of the aggregates a change reads.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &[
                "Stack",
                "Domain",
                "Driven",
                "Design",
                "Adapter",
                "Repository",
                "Memory",
            ];
            let definition = "The crate stack_domain_driven_design_adapter_repository_memory, the one repository in memory of every family.";
            TermText::new(spelling, definition)
        },
    ];
}

impl TryFrom<StackDomainDrivenDesignAdapterRepositoryMemoryContext> for Context {
    type Error = LanguagesError;

    fn try_from(
        _: StackDomainDrivenDesignAdapterRepositoryMemoryContext,
    ) -> Result<Self, Self::Error> {
        let directory_name = StackDomainDrivenDesignAdapterRepositoryMemoryContext::DIRECTORY_NAME;
        let term_texts = StackDomainDrivenDesignAdapterRepositoryMemoryContext::TERM_TEXTS;
        let standard_library_name = StandardLibrary::NAME;
        let foreign_name = ForeignName::from(standard_library_name);
        let foreign_names = vec![foreign_name];
        Self::try_from((directory_name, term_texts, foreign_names))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_definition_in_the_stack_domain_driven_design_adapter_repository_memory_context_is_a_term()
     {
        let context = StackDomainDrivenDesignAdapterRepositoryMemoryContext;

        let context = Context::try_from(context);

        let error = context.err();
        let expectation = None;
        assert_eq!(error, expectation);
    }
}
