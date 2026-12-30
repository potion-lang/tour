%% The Erlang side of one run: loads the program's modules, calls `main`,
%% and prints what it gave. Runs inside the sandbox (src/sandbox.rs), started
%% by src/program.rs before there is a program. A line of its standard input
%% then names a file that holds
%%   {run, [{Name, Files, Main, Tests, Structs, Sources}]}.
%% One entry for each version of the program (src/parts.rs). Files: its
%% modules in Erlang abstract format; Main: {Module, Void} (Void: `main` gives
%% no value) or none; Tests: [{Module, Function, Title}]. Structs:
%% struct atom => {Name, [{Field, any}]}, for 'Potion.repl@':show/3. Sources:
%% the program's own files, #{"Till.potion" => <<"0.2">>}, with the version
%% that wrote them (or <<>>).
%% or, to show the modules as Erlang source and run nothing,
%%   {show, Files}.
%%
%% The answer is the last line of standard output: a 31 byte, then JSON.
-module(tour_run).
-export([main/0, format/2]).

-define(LONGEST, 20000).

main() ->
    ok = io:setopts(standard_io, [{encoding, unicode}]),
    get_ready(),
    Plan = case io:get_line("") of
        eof -> halt(0);
        Line -> string:trim(Line)
    end,
    {ok, [Do]} = file:consult(Plan),
    case Do of
        {show, Files} -> show(Files);
        {run, Versions} -> run(Plan, Versions)
    end.

%% Loads what every run needs, most of it Erlang's compiler, which takes far
%% longer than what the run does with it.
get_ready() ->
    Forms = [form(F) || F <- [
        "-module(ready).",
        "-export([f/2, g/1]).",
        "f(A, B) when is_integer(A), A > 1 -> C = case B of #{k := V} -> V; [H | _] -> H; {x, Y} when Y < A -> <<Y:8, \"a\"/utf8>>; _ -> B#{k => A} end, {C, [X * 2 || X <- [A, 3], X =/= B]};"
        "f(_, B) -> F = fun(X) -> g(X) end, try F(B) catch error:R:S -> {R, S} after ok end.",
        "g(X) -> receive {X, <<N:16, R/binary>>} -> [N | binary_to_list(R)]; _ -> g(X + 1.5) after 10 -> 'Potion.IO':x(X) end."]],
    {ok, ready, _} = compile:forms(Forms, [binary]),
    [code:ensure_loaded(M) || M <- ['Potion.repl@', 'Potion.monitor@', 'Potion.log@', 'Potion.IO', 'Potion.String', 'Potion.List', json, erl_pp, logger_formatter, logger_std_h, unicode_util, io_lib_pretty]],
    _ = json:encode(#{a => <<"b">>}),
    erlang:garbage_collect().

form(Text) ->
    {ok, Tokens, _} = erl_scan:string(Text),
    {ok, Form} = erl_parse:parse_form(Tokens),
    Form.

%% As `potion build --emit-erl` writes it.
show(Files) ->
    io:put_chars(lists:join($\n, [source(F) || F <- Files])),
    answer(#{}).

source(File) ->
    {ok, Forms} = file:consult(File),
    [[erl_pp:form(F, [{encoding, unicode}]) | [$\n || element(1, F) =:= function]]
     || F <- Forms, element(1, F) =/= eof, not is_file(F)].

is_file({attribute, _, file, _}) -> true;
is_file(_) -> false.

run(Plan, [First | _] = Versions) ->
    Files = element(2, First),
    %% OTP's crash reports are pages long; the errors of plain processes and
    %% the program's own warnings stay.
    logger:add_primary_filter(tour, {fun logger_filters:domain/2, {stop, sub, [otp]}}),
    %% The lines of `Log` from `info` on, those of libraries from `notice`.
    logger:add_primary_filter(tour_info, {fun quiet/2, []}),
    logger:set_primary_config(level, info),
    logger:set_handler_config(default, formatter, {?MODULE, #{}}),
    Compiled = [setelement(2, V, [compiled(F) || F <- element(2, V)]) || V <- Versions],
    lists:foreach(fun file:delete/1, [Plan | [F || V <- Versions, F <- element(2, V)]]),
    lists:foreach(fun(V) -> [file:del_dir(filename:dirname(F)) || F <- lists:sublist(element(2, V), 1)] end, Versions),
    Dir = filename:dirname(filename:dirname(hd(Files))),
    _ = file:del_dir(Dir),
    %% One process calls every version's `main`, so what the first one started
    %% (linked to it) is still there for the next.
    {Pid, Ref} = spawn_monitor(fun() ->
        exit({tour, try versions(Compiled, none, Dir) catch _:R:S -> {failed, R, place(S, get('$tour_sources'))} end})
    end),
    receive
        {'DOWN', Ref, process, Pid, {tour, void}} ->
            answer(#{});
        {'DOWN', Ref, process, Pid, {tour, {value, V}}} ->
            answer(#{value => V});
        {'DOWN', Ref, process, Pid, {tour, {failed, R, Place}}} ->
            answer(Place#{error => cut(text(R))});
        {'DOWN', Ref, process, Pid, Why} ->
            answer(#{error => cut(["a linked process ended: ", text(Why)])})
    end.

quiet(#{level := info, meta := #{fields := _}}, _) -> ignore;
quiet(#{level := info}, _) -> stop;
quiet(_, _) -> ignore.

%% The handler's formatter. A line of `Log` is as on the reader's computer,
%% without its time, which would be another at each run.
format(#{meta := #{fields := _}} = Event, _) ->
    [_Time, Line] = string:split('Potion.log@':format(Event, #{format => text}), " "),
    Line;
format(Event, _) ->
    logger_formatter:format(Event, #{single_line => true, template => [level, ": ", msg, "\n"]}).

compiled(File) ->
    {ok, Forms} = file:consult(File),
    {ok, Module, Beam} = compile:forms(Forms, [binary]),
    %% (Without line numbers, to see what a new version changed.)
    Plain = [erl_parse:map_anno(fun(_) -> 0 end, F) || F <- Forms, element(1, F) =/= eof, not is_file(F)],
    {Module, Beam, erlang:md5(term_to_binary(Plain))}.

versions([{Name, Modules, Main, Tests, Structs, Sources} | Rest], Before, Dir) ->
    case Before of
        none -> [{module, M} = code:load_binary(M, atom_to_list(M), Beam) || {M, Beam, _} <- Modules];
        {From, Old} -> update(Modules -- Old, From, Name, Dir)
    end,
    put('$tour_sources', Sources),
    Value = case Main of
        none -> void;
        {Module, Void} ->
            V = Module:main(),
            case Void of
                true -> void;
                false -> {value, cut('Potion.repl@':show(V, any, Structs))}
            end
    end,
    case Rest of
        [] ->
            tests(Tests),
            Value;
        _ ->
            [io:put_chars([Name, " => ", element(2, Value), $\n]) || Value =/= void],
            versions(Rest, {Name, Modules}, Dir)
    end.

%% Loads the changed modules into the running system, as `potion start
%% --watch` does, and prints what it says.
update(Modules, From, To, Dir) ->
    New = filename:join(Dir, "beams"),
    ok = filelib:ensure_path(New),
    [ok = file:write_file(filename:join(New, atom_to_list(M) ++ ".beam"), Beam) || {M, Beam, _} <- Modules],
    code:add_patha(New),
    #{level := Level} = logger:get_primary_config(),
    logger:set_primary_config(level, warning),
    put('$potion_said', []),
    'Potion.watch@':reload([M || {M, _, _} <- Modules], version(From), version(To)),
    Said = lists:reverse(erase('$potion_said')),
    logger:set_primary_config(level, Level),
    io:put_chars(["-- version ", To, " --\n" | Said]).

%% 0.1 is 0.1.0.
version(V) ->
    unicode:characters_to_binary(lists:join($., lists:sublist(string:split(V, ".", all) ++ ["0", "0"], max(3, length(string:split(V, ".", all)))))).

%% `potion test` in small: each test in a process of its own.
tests([]) -> ok;
tests(Tests) ->
    Failed = length([failed || T <- Tests, not test(T)]),
    io:put_chars(case Failed of
        0 -> io_lib:format("~b tests, all passed~n", [length(Tests)]);
        _ -> io_lib:format("~b tests, ~b failed~n", [length(Tests), Failed])
    end).

test({Module, Function, Title}) ->
    Me = self(),
    {Pid, Ref} = spawn_monitor(fun() ->
        Why = try Module:Function(), pass catch _:R:S -> {R, S} end,
        {links, Links} = process_info(self(), links),
        Me ! {self(), Why, Links},
        exit(shutdown)
    end),
    Result = receive
        {Pid, Why, Links} ->
            %% The servers it started have names, which the next test may want.
            Refs = [monitor(process, P) || P <- Links, is_pid(P)],
            [receive {'DOWN', R, process, _, _} -> ok after 1000 -> ok end || R <- [Ref | Refs]],
            Why;
        {'DOWN', Ref, process, Pid, Reason} -> {Reason, []}
    end,
    case Result of
        pass -> io:put_chars(["PASS  ", Title, $\n]), true;
        {R, _} -> io:put_chars(["FAIL  ", Title, "\n      ", why(R), $\n]), false
    end.

why({'$potion_assert', File, Line, _, Detail}) ->
    [File, ", line ", integer_to_list(Line), ": ", case Detail of
        {compare, _, Left, Right} -> ["left is ", 'Potion.test@':show(Left), ", right is ", 'Potion.test@':show(Right)];
        {no_match, Value} -> ["the pattern does not match ", 'Potion.test@':show(Value)];
        _ -> "the value is false"
    end];
why(Reason) -> text(Reason).

text(Reason) -> 'Potion.monitor@':text(Reason).

%% The innermost line of the program itself.
place(Stack, Sources) ->
    Places = [{F, L} || {_, _, _, At} <- Stack, F <- [proplists:get_value(file, At, "")], is_map_key(F, Sources),
                        L <- [proplists:get_value(line, At, 0)], L > 0],
    case Places of
        [{F, L} | _] ->
            Place = #{line => L, file => unicode:characters_to_binary(F)},
            case Sources of
                #{F := <<>>} -> Place;
                #{F := Version} -> Place#{version => Version}
            end;
        [] -> #{}
    end.

cut(Text) ->
    B = unicode:characters_to_binary(Text),
    case string:length(B) > ?LONGEST of
        true -> <<(string:slice(B, 0, ?LONGEST))/binary, "...">>;
        false -> B
    end.

answer(Map) ->
    logged(),
    io:put_chars([$\n, 31, json:encode(Map), $\n]),
    halt(0).

%% The VM gives errors of processes to `logger`, which gives them to the
%% handler, which prints them. All of that may come after the process has ended,
%% so an error of our own follows the last ones: once it is here, they are with
%% the handler, and are not lost or printed after the answer.
logged() ->
    Me = self(),
    Last = spawn(fun() -> receive go -> error(last) end end),
    logger:add_primary_filter(tour_last, {fun
        (#{meta := #{pid := P}}, _) when P =:= Last -> Me ! {last, P}, stop;
        (_, _) -> ignore
    end, []}),
    Last ! go,
    receive {last, Last} -> ok after 500 -> ok end,
    catch logger_std_h:filesync(default).
