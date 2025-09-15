from airdropper.user_listing_tracker import UserListingTracker


class AirdropperSerivce:
    def __init__(self, user_listing_tracker: UserListingTracker):
        self._tracker = user_listing_tracker

    def update_state(self):
        return self._tracker.update_state()

    def airdrop(self):
        return self._tracker.airdrop()
