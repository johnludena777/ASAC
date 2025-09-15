import requests


class DwcApi:
    endpoint = "https://api.degenwhale.club"

    def get_pricing(self, collection_id):
        data = requests.get(
            f"{self.endpoint}/internal/pricing/{collection_id}")
        return data.json()
