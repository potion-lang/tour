# Generic servers

A server can take type parameters, as a struct can. One `Cache<K, V>` is here a cache of users, one of counts and one of prices. `K` and `V` are known in the whole server, so its functions do not write them again.

A supervisor's entry says which types it is for: `Cache<int, User>() as Users;`. `Cache.start` finds them in the values you give, as in `Cache.start({"tea": 2.5})`. An empty cache says nothing about them, so there you write them.

The compiler checks each cache on its own. Try `App.Users.put("1", User("Ada"))`.
