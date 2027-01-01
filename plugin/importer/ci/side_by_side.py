"""Tests that do not need each other, a few at a time: each starts SolidCraft many times. Used by test_import.py. Original code."""

import queue
from concurrent.futures import ThreadPoolExecutor, as_completed

from told import told

AT_ONCE = 3  # The machine of the CI has four cores, and one start uses more than one.


def side_by_side(hosts, scratch, jobs):
    """Each job gets an installed copy that no other uses at that time, and an empty folder. The first fault ends the run."""
    free = queue.SimpleQueue()
    for host in hosts:
        free.put(host)

    def one(i, job):
        folder = scratch / f"job-{i}"
        folder.mkdir()
        host = free.get()
        try:
            job(host, folder)
        finally:
            free.put(host)

    with ThreadPoolExecutor(len(hosts)) as pool:
        done = [pool.submit(one, i, job) for i, job in enumerate(jobs)]
        try:
            for job in as_completed(done):
                job.result()
        except BaseException:
            pool.shutdown(cancel_futures=True)
            raise
    told(len(jobs))
