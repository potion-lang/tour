# The tour's server: docker build -t potion-tour .
# The compiler and the web package come from GitHub, at these commits. After a
# change there, pin.sh puts the newest ones here. (Before FROM: for all stages.)
ARG POTION=1d77c9566fea7e51db26376084486e35fa9b4817
ARG WEB=b01063a20e68d0527483d8adc39ebc8e498bc2ec
FROM rust:1-slim-trixie AS build
ARG POTION WEB
ADD https://github.com/potion-language/potion.git#$POTION /build/potion
ADD https://github.com/potion-language/web.git#$WEB /build/web
# (How many cores the build may use; empty: all.)
ARG JOBS
ENV CARGO_TARGET_DIR=/build/target
WORKDIR /build/potion
RUN cargo build --release --locked --bin potion ${JOBS:+--jobs $JOBS}
WORKDIR /build/tour/sandbox
COPY sandbox .
RUN cargo build --release --locked ${JOBS:+--jobs $JOBS}

# The server, a Potion project. Its web server is a Hex package, which needs
# Elixir's Mix.
FROM erlang:29-slim AS server
ADD --checksum=sha256:f424d6f0bb710a1d4898f2645d8ad6cab3f5eab8d71848c0dda2579d3a8e8a06 \
  https://github.com/elixir-lang/elixir/releases/download/v1.20.5/elixir-otp-29.zip /build/elixir.zip
RUN mkdir /opt/elixir && cd /opt/elixir && \
  erl -noshell -eval '{ok, _} = zip:unzip("/build/elixir.zip"), halt().' && chmod +x bin/*
ENV PATH=/opt/elixir/bin:$PATH LC_ALL=C.UTF-8
# (Mix and Hex check the certificates of what they fetch.)
COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/
COPY --from=build /build/target/release/potion /usr/local/bin/
COPY --from=build /build/web /build/web
WORKDIR /build/tour
COPY potion.toml potion.lock ./
COPY src src
COPY priv priv
RUN potion release && mkdir /tour && tar xzf _build/release/tour-*.tar.gz -C /tour

FROM erlang:29-slim
COPY --from=build /build/target/release/potion-tour /usr/local/bin/
COPY --from=server /tour /tour
WORKDIR /tour
ENV LC_ALL=C.UTF-8 TOUR_SANDBOX=/usr/local/bin/potion-tour TOUR_EBIN=/tour/ebin TOUR_LESSONS=/tour/lessons TOUR_ADDRESS=0.0.0.0:8080
RUN potion-tour prepare
COPY lessons lessons
# (`Check` runs every lesson: an image with a broken lesson is not made. The
# first start writes a file that a read-only container cannot write.)
ARG JOBS
RUN TOUR_SLOTS=$JOBS bin/tour run Check lessons && \
  (bin/tour start & for i in $(seq 60); do sleep 1; potion-tour health && exit; done; exit 1) && \
  test -f releases/RELEASES && rm -rf var
EXPOSE 8080
# Starts as root to give each run a user of its own; compose.yaml leaves it
# only the rights for that.
CMD ["bin/tour", "start"]
