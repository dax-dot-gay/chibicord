mod commands;
use log::warn;
pub use poise::serenity_prelude as serenity;
use poise::{
    CreateReply,
    serenity_prelude::{Color, CreateEmbed},
};

struct Data {}
pub type Ctx<'a> = poise::Context<'a, Data, crate::AppError>;
pub type FError<'a> = poise::FrameworkError<'a, Data, crate::AppError>;

async fn handle_error(error: FError<'_>) {
    warn!("Command error: {error}");
    if let Some(ctx) = error.ctx() {
        let mut error_msg = error.to_string();
        error_msg.truncate(4096);
        let _ = ctx
            .send(
                CreateReply::new().embed(
                    CreateEmbed::new()
                        .color(Color::RED)
                        .title("Command Failure:")
                        .description(error_msg),
                ),
            )
            .await;
    }
}

pub async fn create_client(token: String) -> crate::Result<serenity::Client> {
    let intents = serenity::GatewayIntents::non_privileged();
    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![
                /* COMMANDS */
            ],
            on_error: |err| Box::pin(handle_error(err)),
            ..Default::default()
        })
        .setup(|ctx, _ready, framework| {
            Box::pin(async move {
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                Ok(Data {})
            })
        })
        .build();

    let client = serenity::Client::builder(token, intents)
        .framework(framework)
        .await?;

    Ok(client)
}
