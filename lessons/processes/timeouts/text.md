# When a call times out

A limit such as `timeout 50` ends the waiting, not the work. The server does not know that the caller gave up: it goes on and keeps the new state. So after a timeout you cannot tell whether the state has changed, and trying again can change it twice.

`add` shows that: both tries time out, and the count is 2.

`add_once` takes an id for the request and remembers what it answered. The second try sends the same id, so it gets the first one's answer, and the count is 1. Make the id once, before the first try, and a new one for the next request.

The ids are in the server's state: after a crash they are gone. Work that must never be done twice keeps its id in a database, next to the result.
