# The tour's server: docker build -t potion-tour .
# The compiler and the web package come from GitHub, at these commits. After a
# change there, pin.sh puts the newest ones here. (Before FROM: for all stages.)
ARG POTION=bf782d67a57600ffc57ea5174160e1e1bc18ef9a
ARG WEB=921b9c11effcb6b719c21a9c76dcad15110d5197
FROM rust:1-slim-trixie AS build
ARG POTION WEB
ADD https://github.com/potion-language/potion.git#$POTION /build/potion
ADD https://github.com/potion-language/web.git#$WEB /build/web
WORKDIR /build/tour
COPY Cargo.toml Cargo.lock build.rs ./
COPY src src
COPY runtime runtime
# (How many cores the build may use; empty: all.)
ARG JOBS
RUN cargo build --release --locked ${JOBS:+--jobs $JOBS}

FROM erlang:29-slim
COPY --from=build /build/tour/target/release/potion-tour /usr/local/bin/
WORKDIR /tour
COPY tour.toml ./
COPY web web
COPY lessons lessons
ENV TOUR_CONTENT=/tour TOUR_EBIN=/tour/ebin TOUR_ADDRESS=0.0.0.0:8080
# (`check` runs every lesson: an image with a broken lesson is not made.)
ARG JOBS
RUN potion-tour prepare && TOUR_SLOTS=$JOBS potion-tour check
EXPOSE 8080
# Starts as root to give each run a user of its own; compose.yaml leaves it
# only the rights for that.
CMD ["potion-tour", "serve"]
