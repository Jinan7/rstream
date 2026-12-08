# Define your item pipelines here
#
# Don't forget to add your pipeline to the ITEM_PIPELINES setting
# See: https://docs.scrapy.org/en/latest/topics/item-pipeline.html


# useful for handling different item types with a single interface
from itemadapter import ItemAdapter
from scrapy.pipelines.images import ImagesPipeline
import mimetypes
import dateparser
from durations import Duration
from crawler.items import MovieInfoItem

class PortraitPipeline(ImagesPipeline):
    

    def file_path(self, request, response = None, info = None, *, item = None):
        adapter = ItemAdapter(item)
        name = adapter.get("title")
        file_name = f"{name}/portrait"

        if response is None:
            return file_name

        content_type = response.headers["Content-Type"].decode()
        return file_name + (mimetypes.guess_extension(content_type) or "")

    def item_completed(self, results, item, info):
        adapter = ItemAdapter(item)
        adapter["image_urls"] = [adapter["banner_url"]]
        
        return item

class BannerPipeline(ImagesPipeline):

    def file_path(self, request, response = None, info = None, *, item = None):
        adapter = ItemAdapter(item)
        name = adapter.get("title")
        file_name = f"{name}/banner"

        if response is None:
            return file_name

        content_type = response.headers["Content-Type"].decode()
        return file_name + (mimetypes.guess_extension(content_type) or "")
    
class MovieInfoPipeline:

    def process_item(self, item):

        adapter = ItemAdapter(item)

        release_date = adapter.get("release_date")
        release_date = dateparser.parse(release_date)
        release_date = release_date.strftime("%Y %m %d")
        duration = adapter.get("duration")
        duration = int(Duration(duration).to_minutes())
        rating = adapter.get("rating")
        rating = float(rating.rstrip("%").strip())
        genres = self.parse_genres(adapter.get("genres"))
        return MovieInfoItem(
            title=adapter.get("title"),
            release_date=release_date,
            duration=duration,
            rating=rating,
            genres=genres,
            directors=adapter.get("directors"),
            writers=adapter.get("writers"),
            stars=adapter.get("stars"),
            summary=adapter.get("summary"),
        )


    def parse_genres(self, genres):

        result = []
        for genre in genres:
            items = genre.split('&')
            for item in items:
                item = item.strip()
                result.append(item.lower())

        return result