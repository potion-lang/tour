# The tour's server: docker build -t potion-tour .
# The compiler and the web package come from GitHub, at these commits. After a
# change there, pin.sh puts the newest ones here. (Before FROM: for all stages.)
ARG POTION=c84b763f699e15683fdd2af9c7acca5d44d4288e
ARG WEB=f972751e1d6694d5a2bd8778e5f7176d84301d5e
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
