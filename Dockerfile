# Le serveur de Palabre, avec sa page web. Utilisé par render.yaml.
FROM rust:1-slim AS atelier
WORKDIR /code
COPY . .
RUN cargo build --profile serveur --package discussion-serveur

FROM debian:stable-slim
WORKDIR /palabre
COPY --from=atelier /code/target/serveur/discussion-serveur .
COPY docs/palabre page
ENV PALABRE_PAGE=page PORT=10000
USER nobody
CMD ["./discussion-serveur"]
