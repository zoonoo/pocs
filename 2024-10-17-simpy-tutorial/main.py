import simpy


def customer(env, name, counter):
    with counter.request() as req:
        yield req
        print(f"{name} is served at {env.now}")
        yield env.timeout(2)
        print(f"{name} leaves the bank at {env.now}")


env = simpy.Environment()

counter = simpy.Resource(env, capacity=2)

for i in range(5):
    env.process(customer(env, f"Customer {i}", counter))

env.run()
